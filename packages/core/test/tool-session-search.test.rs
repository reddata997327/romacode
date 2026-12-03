//! Rust counterpart of the TypeScript module `romacode/packages/core/test/tool-session-search.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { DateTime, Effect, Layer, Schema } from "effect"
//   import { Bus } from "@romacode/core/bus"
//   import { Config } from "@romacode/core/config"
//   import { Database } from "@romacode/core/database/database"
//   import { Location } from "@romacode/core/location"
//   import { Plugin } from "@romacode/core/plugin"
//   import { PluginHost } from "@romacode/core/plugin/host"
//   import { Project } from "@romacode/core/project"
//   import { ProjectTable } from "@romacode/core/project/sql"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Session } from "@romacode/core/session"
//   import { SessionMessage } from "@romacode/core/session/message"
//   import { SessionSearch } from "@romacode/core/session/search"
//   import { SessionSearchIndex } from "@romacode/core/session/search-index"
//   import { SessionMessageTable, SessionTable } from "@romacode/core/session/sql"
//   import { Tool } from "@romacode/core/tool"
//   import { SessionSearchTools } from "@romacode/core/tool/plugin/session-search"
//   import { Document, Event, Info } from "@romacode/schema/config"
//   import { ConfigExperimental } from "@romacode/schema/config/experimental"
//   import { testEffect } from "./lib/effect"
//   import { drain } from "./lib/clock"
//   import { codeModeListings, executeTool, toolIdentity } from "./lib/tool"
//   import { makePluginTestLayer } from "./plugin/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const callerSession = Session.ID.make("ses_caller")
const targetSession = Session.ID.make("ses_target")
const targetMessage = SessionMessage.ID.make("msg_target")
const encode = Schema.encodeSync(SessionMessage.Info)

const documents = (on?: boolean) =>
  on === undefined
    ? []
    : [new Document({ type: "document", info: new Info({ experimental: new ConfigExperimental.Info({ sqlite_fts: on }) }) })]

const it = testEffect(SessionSearch.layer.pipe(Layer.provideMerge(makePluginTestLayer())))

const paths = (registry: Tool.Interface) =>
  registry
    .snapshot()
    .pipe(
      Effect.map((snapshot) =>
        snapshot.codeModeCatalog ? codeModeListings(snapshot.codeModeCatalog).map((tool) => tool.path) : [],
      ),
    )

const runCode = (registry: Tool.Interface, code: string) =>
  executeTool(registry, {
    sessionID: callerSession,
    ...toolIdentity,
    call: { type: "tool-call", id: `call-${code.length}`, name: "execute", input: { code } },
  })

describe("SessionSearchTools", () => {
  it.live("registers session_search and session_read only when sqlite_fts is enabled, and reloads on config.updated", () =>
    Effect.gen(function* () {
      const bus = yield* Bus.Service
      const config = yield* Config.Test
      const plugins = yield* Plugin.Service
      const tools = yield* Tool.Service
      yield* config.setEntries(documents(false))
      yield* SessionSearchTools.Plugin.effect(yield* PluginHost.make(plugins, "test"))

      expect(yield* paths(tools)).not.toContain("romacode.session.search")
      expect(yield* paths(tools)).not.toContain("romacode.session.read")

      yield* config.setEntries(documents(true))
      yield* bus.publish(Event.Updated, {})
      const deadline = Date.now() + 5_000
      while (!(yield* paths(tools)).includes("romacode.session.search") && Date.now() < deadline) {
        yield* Effect.sleep("5 millis")
      }

      expect(yield* paths(tools)).toContain("romacode.session.search")
      expect(yield* paths(tools)).toContain("romacode.session.read")

      const listed = yield* tools.list()
      const searchTool = listed.find((def) => def.name === "search")
      const readTool = listed.find((def) => def.name === "read")
      expect(searchTool?.options?.namespace).toBe("romacode.session")
      expect(searchTool?.options?.codemode).toEqual({ idempotent: true })
      expect(readTool?.options?.namespace).toBe("romacode.session")
      expect(readTool?.options?.codemode).toEqual({ idempotent: true })
    }),
  )

  it.effect("executes session_search and session_read through Code Mode", () =>
    Effect.gen(function* () {
      const db = (yield* Database.Service).db
      const config = yield* Config.Test
      const plugins = yield* Plugin.Service
      const tools = yield* Tool.Service
      const location = yield* Location.Service

      const elsewhere = Project.ID.make("prj_elsewhere")
      yield* db
        .insert(ProjectTable)
        .values([
          { id: location.project.id, worktree: AbsolutePath.make(location.directory), sandboxes: [] },
          { id: elsewhere, worktree: AbsolutePath.make("/elsewhere"), sandboxes: [] },
        ])
        .onConflictDoNothing()
        .run()
        .pipe(Effect.orDie)
      yield* db
        .insert(SessionTable)
        .values({
          id: Session.ID.make("ses_elsewhere"),
          project_id: elsewhere,
          slug: "elsewhere",
          directory: "/elsewhere",
          title: "Walrus elsewhere",
          version: "test",
          time_created: 1_700_000_000_000,
          time_updated: 1_700_000_000_000,
        })
        .run()
        .pipe(Effect.orDie)
      yield* db
        .insert(SessionTable)
        .values({
          id: targetSession,
          project_id: location.project.id,
          slug: "target",
          directory: "/project",
          title: "Walrus notes",
          version: "test",
          time_created: 1_700_000_000_000,
          time_updated: 1_700_000_000_000,
        })
        .run()
        .pipe(Effect.orDie)
      const message = SessionMessage.User.make({
        id: targetMessage,
        type: "user",
        text: "We decided on compact walrus layout",
        time: { created: DateTime.makeUnsafe(1_700_000_000_000) },
      })
      const { id: _, type, ...data } = encode(message)
      yield* db
        .insert(SessionMessageTable)
        .values({
          id: targetMessage,
          session_id: targetSession,
          type,
          seq: 1,
          time_created: 1_700_000_000_000,
          time_updated: 1_700_000_000_000,
          data,
        })
        .run()
        .pipe(Effect.orDie)
      yield* SessionSearchIndex.ensure(db)
      while (!(yield* SessionSearchIndex.buildChunk(db)).done) {}

      yield* config.setEntries(documents(true))
      const bus = yield* Bus.Service
      yield* bus.publish(Event.Updated, {})
      yield* drain
      yield* SessionSearchTools.Plugin.effect(yield* PluginHost.make(plugins, "test"))

      // Defaults to the caller's project; scope: "all" widens it.
      const searched = yield* runCode(tools, `return await tools.romacode.session.search({ query: "walrus" })`)
      expect(searched.status).toBe("completed")
      const scoped = JSON.parse(searched.content?.[0]?.type === "text" ? searched.content[0].text : "")
      expect(scoped.results.map((r: { sessionID: string }) => r.sessionID)).toEqual([targetSession])
      const everywhere = yield* runCode(tools, `return await tools.romacode.session.search({ query: "walrus", scope: "all" })`)
      const all = JSON.parse(everywhere.content?.[0]?.type === "text" ? everywhere.content[0].text : "")
      expect(all.results.map((r: { sessionID: string }) => r.sessionID).toSorted()).toEqual(["ses_elsewhere", targetSession].toSorted())

      const read = yield* runCode(
        tools,
        `return await tools.romacode.session.read({ sessionID: ${JSON.stringify(targetSession)}, messageID: ${JSON.stringify(targetMessage)} })`,
  "#;
