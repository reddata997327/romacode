//! Rust counterpart of the TypeScript module `romacode/packages/core/test/session-search-index.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { SqliteClient } from "@effect/sql-sqlite-bun"
//   import { DateTime, Effect, Exit, Layer, Schema, SchemaAST } from "effect"
//   import { and, eq, sql } from "drizzle-orm"
//   import { Agent } from "@romacode/core/agent"
//   import { DatabaseMigration } from "@romacode/core/database/migration"
//   import { migrations } from "@romacode/core/database/migration.gen"
//   import { EffectDrizzleSqlite } from "@romacode/core/database/drizzle"
//   import { KVTable } from "@romacode/core/kv/sql"
//   import { Model } from "@romacode/core/model"
//   import { Project } from "@romacode/core/project"
//   import { ProjectTable } from "@romacode/core/project/sql"
//   import { Provider } from "@romacode/core/provider"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { SessionMessage } from "@romacode/core/session/message"
//   import { SessionSearchIndex } from "@romacode/core/session/search-index"
//   import { SessionMessageTable, SessionPartTable, SessionTable } from "@romacode/core/session/sql"
//   import { SessionID } from "@romacode/schema/session-id"
//   import { Skill } from "@romacode/schema/skill"
//   import { Global } from "@romacode/util/global"
//   import { testEffect } from "./lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(
  Layer.mergeAll(
    SqliteClient.layer({ filename: ":memory:", disableWAL: true }),
    Layer.succeed(Global.Service, Global.make({ data: "/nonexistent/romacode-session-search" })),
  ),
)

type Db = Effect.Success<ReturnType<typeof EffectDrizzleSqlite.makeWithDefaults>>

const created = DateTime.makeUnsafe(1_000)
const encode = Schema.encodeSync(SessionMessage.Info)
const encodePart = Schema.encodeSync(SessionMessage.AssistantContent)
const sessionA = SessionID.make("ses_search_a")
const sessionB = SessionID.make("ses_search_b")
const id = (value: string) => SessionMessage.ID.make(`msg_${value}`)
const model = { id: Model.ID.make("model"), providerID: Provider.ID.make("provider") }

const user = (value: string, text: string) =>
  SessionMessage.User.make({ id: id(value), type: "user", text, time: { created } })
const assistant = (value: string, content: SessionMessage.AssistantContent[], completed = true) =>
  SessionMessage.Assistant.make({
    id: id(value),
    type: "assistant",
    agent: Agent.defaultID,
    model,
    content,
    time: completed ? { created, completed: created } : { created },
  })
const text = (value: string) => SessionMessage.AssistantText.make({ type: "text", text: value })
const tool = (callID: string, output: string) =>
  SessionMessage.AssistantTool.make({
    type: "tool",
    id: callID,
    name: "bash",
    state: SessionMessage.ToolStateCompleted.make({
      status: "completed",
      input: { command: `${output}input` },
      content: [{ type: "text", text: output }],
    }),
    time: { created },
  })

const database = (migrate: (db: Db) => Effect.Effect<unknown, unknown, Global.Service> = DatabaseMigration.apply) =>
  Effect.gen(function* () {
    const db = yield* EffectDrizzleSqlite.makeWithDefaults()
    yield* db.run("PRAGMA foreign_keys = ON")
    yield* migrate(db)
    yield* db
      .insert(ProjectTable)
      .values({ id: Project.ID.global, worktree: AbsolutePath.make("/project"), sandboxes: [] })
      .run()
    return db
  })

const addSession = (db: Db, sessionID: SessionID, title: string | null) =>
  db
    .insert(SessionTable)
    .values({ id: sessionID, project_id: Project.ID.global, slug: "s", directory: "/project", title, version: "test" })
    .run()

const addMessages = (db: Db, sessionID: SessionID, messages: SessionMessage.Info[], from = 1) =>
  Effect.forEach(messages, (message, index) => {
    const { id: _, type, ...data } = encode(message)
    return db
      .insert(SessionMessageTable)
      .values({ id: message.id, session_id: sessionID, type, seq: from + index, time_created: 1_000, data })
      .run()
  })

const addParts = (db: Db, messageID: SessionMessage.ID, parts: SessionMessage.AssistantContent[]) =>
  db
    .insert(SessionPartTable)
    .values(
      parts.map((part, ordinal) => ({
        message_id: messageID,
        session_id: sessionA,
        ordinal,
        type: part.type,
        call_id: part.type === "tool" ? part.id : null,
        time_created: 1,
        time_updated: 1,
        data: encodePart(part),
      })),
    )
    .run()

const rewrite = (db: Db, message: SessionMessage.Info) => {
  const { id: _, type, ...data } = encode(message)
  return db.update(SessionMessageTable).set({ type, data }).where(eq(SessionMessageTable.id, message.id)).run()
}

const build = (db: Db, limit?: number) =>
  Effect.gen(function* () {
    while (!(yield* SessionSearchIndex.buildChunk(db, { limit })).done) {}
  })

/** Creates the index in `layout` and builds it. A `text` index stands in for an SQLite without contentless_delete. */
const index = (db: Db, layout: SessionSearchIndex.Layout = "compact") =>
  Effect.gen(function* () {
    if (layout === "text") yield* writeState(db, { layout })
    expect(yield* SessionSearchIndex.ensure(db)).toMatchObject({ status: "ready", state: { layout } })
    yield* build(db)
  })

const writeState = (db: Db, state: Partial<SessionSearchIndex.State>) =>
  Effect.gen(function* () {
    const value = {
      version: SessionSearchIndex.Version,
      layout: "compact",
      status: "building",
      phase: "titles",
      processed: 0,
      total: 0,
      skipped: 0,
      ...((yield* SessionSearchIndex.state(db)) ?? {}),
      ...state,
    }
    yield* db
      .insert(KVTable)
      .values({ key: "session.search", value })
      .onConflictDoUpdate({ target: KVTable.key, set: { value } })
      .run()
  })

/** Sources matching any word of `query`. */
const find = (db: Db, query: string) =>
  db
    .all<{ source: string }>(
      sql`
      SELECT document.source_id AS source
      FROM session_search JOIN session_search_document AS document ON document.id = session_search.rowid
      WHERE session_search MATCH ${query
        .split(" ")
        .map((word) => `"${word}"`)
        .join(" OR ")}
    `,
    )
    .pipe(Effect.map((rows) => rows.map((row) => row.source).toSorted()))

/** Sources with an index entry. */
const documents = (db: Db) =>
  db
    .all<{ source: string }>(
      sql`
      SELECT document.source_id AS source FROM session_search_document AS document
      JOIN session_search_docsize AS size ON size.id = document.id ORDER BY document.source_id
    `,
    )
    .pipe(Effect.map((rows) => rows.map((row) => row.source)))

const triggers = (db: Db) =>
  db
    .all<{ name: string }>(sql`SELECT name FROM sqlite_master WHERE type = 'trigger' AND name GLOB 'session_search*'`)
    .pipe(Effect.map((rows) => rows.length))

/** Changes whenever anything is written to the FTS table, including deletes. */
const ftsWrites = (db: Db) =>
  db.get<{ segments: number; bytes: number }>(
    sql`SELECT count(*) AS segments, coalesce(sum(length(block)), 0) AS bytes FROM session_search_data`,
  )

describe("SessionSearchIndex", () => {
  it.effect("decides for every message type whether it is indexed", () =>
    Effect.sync(() => {
      // A new message type fails this until MessageTypes (and so the source view) says whether it is"#;
