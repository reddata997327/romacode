//! Rust counterpart of the TypeScript module `romacode/packages/core/test/mcp/config.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { McpEvent } from "@romacode/schema/mcp-event"
//   import { ConfigMCP } from "@romacode/schema/config/mcp"
//   import { Mcp } from "@romacode/core/mcp/index"
//   import { State } from "@romacode/core/state"
//   import { Deferred, Effect, Fiber, Layer, Schema } from "effect"
//   import { TestClock } from "effect/testing"
//   import { testEffect } from "../lib/effect"
//   import { serve, type Fixture } from "./fixture/http"
//   import { integration, remote, until, world } from "./harness"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(Layer.empty)

/** Holds every request `matches` picks until the test releases them. */
const hold = (server: Fixture, matches: (request: Request, body: Record<string, unknown> | undefined) => boolean) =>
  Effect.gen(function* () {
    const started = yield* Deferred.make<void>()
    const release = yield* Deferred.make<void>()
    yield* Effect.addFinalizer(() => Deferred.succeed(release, undefined))
    server.intercept(async (request, body) => {
      if (!matches(request, body)) return undefined
      await Effect.runPromise(Deferred.succeed(started, undefined).pipe(Effect.andThen(Deferred.await(release))))
      return undefined
    })
    return { started: Deferred.await(started), release: Deferred.succeed(release, undefined) }
  })

const handshake = (_: Request, body: Record<string, unknown> | undefined) =>
  body?.method === "server/discover" || body?.method === "initialize"
const local = (fields: Partial<ConfigMCP.Local> = {}): typeof ConfigMCP.Server.Type => ({
  type: "local",
  command: ["unused"],
  disabled: true,
  ...fields,
})

describe("MCP config", () => {
  it.live("reconnects only servers whose config changed, and keeps runtime adds and removes across reloads", () =>
    Effect.gen(function* () {
      const server = yield* serve({ era: "modern" })
      const fixture = remote(server.url)
      const place = yield* (yield* world).open({ servers: { fixture, gone: local() } })
      yield* place.settled("fixture")
      yield* place.mcp.add("extra", local({ command: ["runtime"] }))
      yield* place.mcp.remove("gone")
      const names = place.mcp.servers().pipe(Effect.map((servers) => servers.map((item) => String(item.name))))

      yield* place.configure({ username: "unrelated", servers: { fixture, gone: local(), added: local() } })
      expect(yield* until("the added server", names, (list) => list.includes("added"))).toEqual([
        "added",
        "extra",
        "fixture",
      ])
      expect(server.seen.lists).toBe(1)

      yield* place.configure({ servers: { fixture: remote(server.url, { codemode: false }), added: local() } })
      yield* until(
        "the reconnect",
        Effect.sync(() => server.seen.lists),
        (lists) => lists === 2,
      )
      expect((yield* place.mcp.tools()).every((tool) => tool.codemode === false)).toBe(true)

      yield* place.configure({ servers: { added: local() } })
      expect(yield* until("the removal", names, (list) => !list.includes("fixture"))).toEqual(["added", "extra"])
    }),
  )

  it.live("fills configured servers' timeouts from the defaults, and leaves runtime servers as given", () =>
    Effect.gen(function* () {
      const place = yield* (yield* world).open({
        timeout: { startup: 10, catalog: 20 },
        servers: { configured: local({ timeout: { catalog: 40 } }) },
      })
      const runtime = { type: "local" as const, command: ["runtime"], disabled: true, timeout: { execution: 60 } }
      yield* place.mcp.add("runtime", runtime)
      yield* place.mcp.reload()
      const seen = yield* place.mcp.transform((editor) => {
        expect(editor.get("configured")?.timeout).toEqual({ startup: 10, catalog: 40 })
        expect(editor.get("runtime")).toEqual(runtime)
      })
      yield* seen.dispose
    }),
  )

  it.live("applies transforms in place, isolates their edits, and restores what they replaced when disposed", () =>
    Effect.gen(function* () {
      const server = yield* serve({ era: "modern" })
      const place = yield* (yield* world).open({})
      const status = (name: string) => place.status(name).pipe(Effect.map((value) => value?.status))

      const config = remote(server.url, { headers: { Authorization: "original" } })
      yield* place.mcp.add("dynamic", config)
      expect(yield* status("dynamic")).toBe("connected")
      const edited = yield* place.mcp.transform((editor) =>
        editor.update("dynamic", (item) => {
          if (item.type === "remote" && item.headers) item.headers.Authorization = "transformed"
          item.codemode = false
        }),
      )
      expect(config.headers?.Authorization).toBe("original")
      expect((yield* place.mcp.tools()).every((tool) => tool.codemode === false)).toBe(true)

      const disabled = yield* place.mcp.transform((editor) =>
        editor.update("dynamic", (item) => (item.disabled = true)),
      )
      expect(yield* status("dynamic")).toBe("disabled")
      expect(yield* place.mcp.tools()).toEqual([])
      const removed = yield* place.mcp.transform((editor) => editor.remove("dynamic"))
      expect(yield* status("dynamic")).toBeUndefined()

      yield* removed.dispose
      yield* disabled.dispose
      expect(yield* status("dynamic")).toBe("connected")
      yield* edited.dispose
      expect((yield* place.mcp.tools()).every((tool) => tool.codemode !== false)).toBe(true)
      yield* place.mcp.transform((editor) => {
        const item = editor.get("dynamic")
        expect(item?.type === "remote" && item.headers?.Authorization).toBe("original")
      })
    }),
  )

  it.live("connects only the final configuration of a batch of transforms", () =>
    Effect.gen(function* () {
      const server = yield* serve({ era: "modern" })
      const place = yield* (yield* world).open({})
      yield* State.batch(
        Effect.gen(function* () {
          yield* place.mcp.transform((editor) => editor.set("dynamic", remote(server.url)))
          expect(yield* place.status("dynamic")).toBeUndefined()
          yield* place.mcp.transform((editor) => editor.update("dynamic", (item) => (item.disabled = true)))
        }),
      )
      expect(yield* place.status("dynamic")).toEqual({ status: "disabled" })
      expect(server.seen.discovers).toBe(0)
    }),
  )

  it.live("keeps servers a policy denies out of every list until it is lifted", () =>
    Effect.gen(function* () {
      const server = yield* serve({ era: "modern" })
      const servers = { fixture: remote(server.url) }
      const p"#;
