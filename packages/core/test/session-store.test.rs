//! Rust counterpart of the TypeScript module `romacode/packages/core/test/session-store.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { asc, eq } from "drizzle-orm"
//   import { Effect } from "effect"
//   import { Bus } from "@romacode/core/bus"
//   import { Config } from "@romacode/core/config"
//   import { Database } from "@romacode/core/database/database"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { ProjectTable } from "@romacode/core/project/sql"
//   import { SessionProjector } from "@romacode/core/session/projector"
//   import { SessionHistory } from "@romacode/core/session/history"
//   import { SessionMessageTable, SessionPartTable } from "@romacode/core/session/sql"
//   import { SessionStore } from "@romacode/core/session/store"
//   import { Agent } from "@romacode/schema/agent"
//   import { Document, Info } from "@romacode/schema/config"
//   import { ConfigExperimental } from "@romacode/schema/config/experimental"
//   import { Event } from "@romacode/schema/event"
//   import { Model } from "@romacode/schema/model"
//   import { Project } from "@romacode/schema/project"
//   import { Provider } from "@romacode/schema/provider"
//   import { AbsolutePath } from "@romacode/schema/schema"
//   import { Session } from "@romacode/schema/session"
//   import { SessionEvent } from "@romacode/schema/session-event"
//   import { SessionMessage } from "@romacode/schema/session-message"
//   import { LayerNode } from "@romacode/util/effect/layer-node"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(
  AppNodeBuilder.build(LayerNode.group([Database.node, Bus.node, SessionProjector.node, SessionStore.node]), [
    Bus.node.replace(Bus.configured({ persist: true })),
  ]),
)
const partRows = Config.testLayer([
  new Document({
    type: "document",
    info: new Info({ experimental: new ConfigExperimental.Info({ part_rows: true }) }),
  }),
])

const seedSessions = (rows: { id: string; updated: number; title?: string }[]) =>
  Effect.gen(function* () {
    const database = yield* Database.Service
    const bus = yield* Bus.Service
    const directory = AbsolutePath.make("/project")
    yield* database.db.insert(ProjectTable).values({ id: Project.ID.global, worktree: directory, sandboxes: [] }).run()
    yield* Effect.forEach(rows, (row) =>
      Effect.gen(function* () {
        const sessionID = Session.ID.make(row.id)
        yield* bus.publish(SessionEvent.Created, {
          sessionID,
          projectID: Project.ID.global,
          location: { directory },
          slug: "store-test",
          version: "test",
        })
        yield* bus.replay({
          id: Event.ID.create(),
          created: row.updated,
          aggregateID: sessionID,
          seq: 1,
          type: Bus.versionedType(SessionEvent.Renamed.type, 1),
          data: { sessionID, title: row.title ?? row.id },
        })
      }),
    )
    return bus
  })

const model = { providerID: Provider.ID.make("anthropic"), id: Model.ID.make("claude-sonnet-4-5") }

/**
 * Writes an assistant row the way the projector does: text in `session_part`, an empty
 * envelope in `session_message`. `inline` writes the legacy shape instead.
 */
const insertAssistant = (input: {
  sessionID: Session.ID
  id: string
  seq: number
  text: string
  completed?: boolean
  error?: boolean
  inline?: boolean
}) =>
  Effect.gen(function* () {
    const database = yield* Database.Service
    const id = SessionMessage.ID.make(input.id)
    yield* database.db
      .insert(SessionMessageTable)
      .values({
        id,
        session_id: input.sessionID,
        seq: input.seq,
        type: "assistant",
        time_created: input.seq,
        time_updated: input.seq,
        data: {
          agent: Agent.ID.make("build"),
          model,
          content: input.inline ? [{ type: "text", text: input.text }] : [],
          time: { created: input.seq, ...(input.completed ? { completed: input.seq + 1 } : {}) },
          ...(input.error ? { error: { type: "test", message: "boom" } } : {}),
        },
      })
      .run()
    if (input.inline) return
    yield* database.db
      .insert(SessionPartTable)
      .values({
        message_id: id,
        session_id: input.sessionID,
        ordinal: 0,
        type: "text",
        time_created: input.seq,
        time_updated: input.seq,
        data: SessionHistory.encodePart({ type: "text", text: input.text }),
      })
      .run()
  })

describe("SessionStore", () => {
  it.effect("lists by updated time and ID with exclusive two-item pages in either direction", () =>
    Effect.gen(function* () {
      yield* seedSessions([
        { id: "ses_d", updated: 20 },
        { id: "ses_z", updated: 10 },
        { id: "ses_a", updated: 30 },
        { id: "ses_c", updated: 20 },
        { id: "ses_y", updated: 10 },
        { id: "ses_e", updated: 30 },
        { id: "ses_b", updated: 20 },
      ])
      const store = yield* SessionStore.Service
      expect((yield* store.list()).map((session) => String(session.id))).toEqual([
        "ses_e",
        "ses_a",
        "ses_d",
        "ses_c",
        "ses_b",
        "ses_z",
        "ses_y",
      ])
      expect((yield* store.list({ order: "asc" })).map((session) => String(session.id))).toEqual([
        "ses_y",
        "ses_z",
        "ses_b",
        "ses_c",
        "ses_d",
        "ses_a",
        "ses_e",
      ])
      const pages: { order: "asc" | "desc"; direction: "next" | "previous"; ids: string[] }[] = [
        { order: "asc", direction: "next", ids: ["ses_d", "ses_a"] },
        { order: "asc", direction: "previous", ids: ["ses_z", "ses_b"] },
        { order: "desc", direction: "next", ids: ["ses_b", "ses_z"] },
        { order: "desc", direction: "previous", ids: ["ses_a", "ses_d"] },
      ]
      yield* Effect.forEach(pages, (page) =>
        Effect.gen(function* () {
          const sessions = yield* store.list({
            order: page.order,
            limit: 2,
            anchor: { id: Session.ID.make("ses_c"), time: 20, direction: page.direction },
          })
          expect(sessions.map((session) => String(session.id))).toEqual(page.ids)
        }),
      )
    }),
  )

  it.effect("searches titles case-insensitively beyond ASCII and keeps LIKE wildcard semantics", () =>
    Effect.gen(function* () {
      yield* seedSessions([
        { id: "ses_cyrillic", updated: 10, title: "Тестова сесия" },
        { id: "ses_ascii", updated: 20, title: "Romacode notes" },
        { id: "ses_percent", updated: 30, title: "100% done" },
        { id: "ses_underscore", updated: 40, title: "file_name [draft]" },
      ])
      const store = yield* SessionStore.Service
      const search = (text: string) =>
        store.list({ search: text }).pipe(Effect.map((sessions) => sessions.map((session) => String(session.id))))

      expect(yield* search("тестова")).toEqual(["ses_cyrillic"])
      expect(yield* search("ТЕСТОВА СЕСИЯ")).toEqual(["ses_cyrillic"])
      expect(yield* search("romacode")).toEqual(["ses_ascii"])
      expect(yield* search("ROMACODE")).toEqual(["ses_ascii"])
      expect(yield* search("тест%сия")).toEqual(["ses_cyrillic"])
      expect(yield* search("OP_NCODE")).toEqual(["ses_ascii"])
      expect(yield* search("100%")).toEqual(["ses_percent"])
      expect(yield* search("file_name")).toEqual(["ses_underscore"])
      expect(yield* search("[DRAFT]")).toEqual(["ses_underscore"])
      expect(yield* search("*")).toEqual([])
      expect(yield* search("?")).toEqual([])
    "#;
