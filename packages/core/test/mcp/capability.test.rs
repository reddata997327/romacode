//! Rust counterpart of the TypeScript module `romacode/packages/core/test/mcp/capability.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import fs from "node:fs/promises"
//   import path from "node:path"
//   import { InMemoryTransport } from "@modelcontextprotocol/client"
//   import { McpEvent } from "@romacode/schema/mcp-event"
//   import { Session } from "@romacode/core/session"
//   import { Skill } from "@romacode/core/skill"
//   import { absurd, Effect, Fiber, Layer } from "effect"
//   import { tmpdirScoped } from "../fixture/tmpdir"
//   import { testEffect } from "../lib/effect"
//   import { serve } from "./fixture/http"
//   import { ELICITATION_URL, LOGO, README, make, type Era } from "./fixture/server"
//   import { DIRECTORIES, first, remote, stdio, until, world, type Place } from "./harness"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(Layer.empty)

// Every way to reach a configured server, with what it must offer. A path that loses a feature fails here, and one
// that gains it has to say so in this table.
type Path = {
  readonly transport: "Http" | "Stdio"
  readonly era: Era
  readonly pool: boolean
  /** One connection serves both Locations. */
  readonly shared: boolean
  readonly events: boolean
}
const paths: ReadonlyArray<Path> = [
  { transport: "Http", era: "modern", pool: false, shared: false, events: true },
  { transport: "Http", era: "modern", pool: true, shared: true, events: true },
  { transport: "Http", era: "legacy", pool: false, shared: false, events: false },
  // A legacy server is never shared: each Location falls back to its own connection.
  { transport: "Http", era: "legacy", pool: true, shared: false, events: false },
  { transport: "Stdio", era: "modern", pool: false, shared: false, events: false },
  { transport: "Stdio", era: "modern", pool: true, shared: true, events: false },
  { transport: "Stdio", era: "legacy", pool: false, shared: false, events: false },
]

const SESSION = Session.ID.make("ses_contract")

describe("MCP capability contract", () => {
  for (const row of paths)
    it.live(`${row.transport} ${row.era} ${row.pool ? "pooled" : "direct"}`, () =>
      Effect.gen(function* () {
        const server = yield* fixture(row)
        const places = yield* world
        // Two Locations in different directories configure the same server.
        const a = yield* places.open({ directory: DIRECTORIES[0], servers: { fixture: server.config } })
        expect(yield* a.settled("fixture")).toEqual({ status: "connected" })
        const b = yield* places.open({ directory: DIRECTORIES[1], servers: { fixture: server.config } })
        expect(yield* b.settled("fixture")).toEqual({ status: "connected" })
        expect((yield* a.mcp.servers())[0]?.title).toBe("Fixture")
        expect(yield* server.connections).toBe(row.shared ? 1 : 2)

        yield* tools(a, b)

        expect((yield* a.mcp.prompts()).map((prompt) => prompt.name)).toEqual(["greet"])
        expect((yield* b.mcp.prompt({ server: "fixture", name: "greet", args: { name: "bob" } }))?.messages).toEqual([
          { role: "user", content: { type: "text", text: "hi bob" } },
        ])
        for (const place of [a, b]) yield* until("the prompt command", place.commands.get("fixture:greet"), Boolean)

        const catalog = yield* a.mcp.resourceCatalog()
        expect(catalog.resources.map((resource) => [resource.server, resource.uri])).toEqual([["fixture", README.uri]])
        expect(catalog.templates.map((template) => template.uriTemplate)).toContain("docs://{path}")
        expect(yield* b.mcp.readResource({ server: "fixture", uri: README.uri })).toEqual({
          server: "fixture",
          uri: README.uri,
          contents: [
            { type: "text", ...README },
            { type: "blob", ...LOGO },
          ],
        })

        // Skills are listed for every Location, loaded with their digests checked, and replace the instructions.
        const deploy = Skill.ID.make("fixture:deploy")
        for (const place of [a, b])
          yield* until("the skill", place.skills.list(), (list) => list.some((skill) => skill.id === deploy))
        expect(yield* b.skills.content(deploy)).toBe("# Deploy\n\nRun scripts/run.sh.\n")
        expect(yield* a.mcp.instructions()).toEqual([])

        yield* elicitations(a, b)

        // A Location's own connection answers with its directory; a shared one belongs to no directory.
        const roots = yield* a.mcp.callTool({ server: "fixture", name: "roots" }).pipe(Effect.result)
        if (row.shared) expect(roots._tag === "Failure" && roots.failure.message).toContain("roots/list")
        else
          expect(roots._tag === "Success" && roots.success.structured).toEqual({
            kind: "roots",
            roots: [{ uri: Bun.pathToFileURL(a.directory).href }],
          })

        // A list change the server announces reaches every Location it reaches. Separate processes keep separate lists.
        yield* a.mcp.callTool({ server: "fixture", name: "change" })
        for (const place of server.reaches(a, b))
          yield* until("the added tool", place.mcp.tools(), (list) => list.some((tool) => tool.name === "added_1"))

        expect((yield* a.mcp.events("fixture")) !== undefined).toBe(row.events)
        if (row.events && server.events) {
          const subscription = yield* a.mcp.subscribe("fixture", { name: "job.finished" })
          yield* server.events.opened
          const eventId = server.events.emit()
          expect(
            (yield* first(
              "the event",
              Effect.sync(() => a.published(McpEvent.ExperimentalEvent)),
            )).data,
          ).toMatchObject({
            id: subscription.id,
            eventId,
            data: { eventId },
          })
        }
      }),
    )

  // A client-hosted server reaches only the tool surface.
  it.live("attached", () =>
    Effect.gen(function* () {
      const places = yield* world
      const a = yield* places.open({ directory: DIRECTORIES[0] })
      const b = yield* places.open({ directory: DIRECTORIES[1] })
      for (const place of [a, b]) {
        const [client, transport] = InMemoryTransport.createLinkedPair()
        const server = make({}, { added: [] }, () => void server.sendToolListChanged())
        yield* Effect.acquireRelease(
          Effect.promise(() => server.connect(transport)),
          () => Effect.promise(() => server.close()),
        )
        yield* place.mcp.attach("fixture", client)
      }
      expect(yield* a.mcp.servers()).toEqual([])
      yield* tools(a, b)
      yield* elicitations(a, b)
      expect((yield* a.mcp.callTool({ server: "fixture", name: "roots" })).structured).toEqual({
        kind: "roots",
        roots: [{ uri: Bun.pathToFileURL(a.directory).href }],
      })
      yield* a.mcp.callTool({ serve"#;
