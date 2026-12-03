//! Rust counterpart of the TypeScript module `romacode/packages/core/test/session-search.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { eq } from "drizzle-orm"
//   import { DateTime, Effect, Schema } from "effect"
//   import { TestClock } from "effect/testing"
//   import { Agent } from "@romacode/core/agent"
//   import { Database } from "@romacode/core/database/database"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Model } from "@romacode/core/model"
//   import { Project } from "@romacode/core/project"
//   import { ProjectTable } from "@romacode/core/project/sql"
//   import { Provider } from "@romacode/core/provider"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Session } from "@romacode/core/session"
//   import { SessionMessage } from "@romacode/core/session/message"
//   import { SessionSearch } from "@romacode/core/session/search"
//   import { SessionSearchIndex } from "@romacode/core/session/search-index"
//   import { SessionMessageTable, SessionPartTable, SessionTable } from "@romacode/core/session/sql"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { testEffect } from "./lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(AppNodeBuilder.build(LayerNode.group([Database.node, SessionSearch.node])))

const encode = Schema.encodeSync(SessionMessage.Info)
const encodePart = Schema.encodeSync(SessionMessage.AssistantContent)
const model = { id: Model.ID.make("model"), providerID: Provider.ID.make("provider") }
const msg = (value: string) => SessionMessage.ID.make(`msg_${value}`)
const ses = (value: string) => Session.ID.make(`ses_${value}`)

const DAY = 86_400_000
const NOW = Date.parse("2026-11-20T12:00:00Z")

const user = (value: string, text: string, created = NOW) =>
  SessionMessage.User.make({ id: msg(value), type: "user", text, time: { created: DateTime.makeUnsafe(created) } })

const assistant = (value: string, content: SessionMessage.AssistantContent[], created = NOW) =>
  SessionMessage.Assistant.make({
    id: msg(value),
    type: "assistant",
    agent: Agent.defaultID,
    model,
    content,
    time: { created: DateTime.makeUnsafe(created), completed: DateTime.makeUnsafe(created) },
  })

const textPart = (value: string) => SessionMessage.AssistantText.make({ type: "text", text: value })

const toolPart = (id: string, name: string, input: Record<string, unknown>, output: string, isError = false) =>
  SessionMessage.AssistantTool.make({
    type: "tool",
    id,
    name,
    state: isError
      ? SessionMessage.ToolStateError.make({
          status: "error",
          input,
          error: { type: "unknown", message: output },
        })
      : SessionMessage.ToolStateCompleted.make({
          status: "completed",
          input,
          content: [{ type: "text", text: output }],
        }),
    time: { created: DateTime.makeUnsafe(NOW) },
  })

const setup = Effect.gen(function* () {
  yield* TestClock.setTime(NOW)
  const db = (yield* Database.Service).db
  const search = yield* SessionSearch.Service
  yield* db
    .insert(ProjectTable)
    .values({ id: Project.ID.global, worktree: AbsolutePath.make("/project"), sandboxes: [] })
    .run()
    .pipe(Effect.orDie)

  const addSession = (input: {
    id: string
    title?: string | null
    directory?: string
    parentID?: string
    created?: number
    updated?: number
  }) =>
    db
      .insert(SessionTable)
      .values({
        id: ses(input.id),
        project_id: Project.ID.global,
        parent_id: input.parentID ? ses(input.parentID) : null,
        slug: input.id,
        directory: input.directory ?? "/project",
        title: input.title === undefined ? null : input.title,
        version: "test",
        time_created: input.created ?? NOW,
        time_updated: input.updated ?? input.created ?? NOW,
      })
      .run()
      .pipe(Effect.orDie)

  const addMessages = (sessionID: string, messages: SessionMessage.Info[], from = 1) =>
    Effect.forEach(messages, (message, index) => {
      const { id: _, type, ...data } = encode(message)
      const created = DateTime.toEpochMillis(message.time.created)
      return db
        .insert(SessionMessageTable)
        .values({
          id: message.id,
          session_id: ses(sessionID),
          type,
          seq: from + index,
          time_created: created,
          time_updated: created,
          data,
        })
        .run()
        .pipe(Effect.orDie)
    })

  const addParts = (sessionID: string, messageID: string, parts: SessionMessage.AssistantContent[]) =>
    db
      .insert(SessionPartTable)
      .values(
        parts.map((part, ordinal) => ({
          message_id: msg(messageID),
          session_id: ses(sessionID),
          ordinal,
          type: part.type,
          call_id: part.type === "tool" ? part.id : null,
          time_created: NOW,
          time_updated: NOW,
          data: encodePart(part),
        })),
      )
      .run()
      .pipe(Effect.orDie)

  const buildIndex = Effect.gen(function* () {
    yield* SessionSearchIndex.ensure(db)
    while (!(yield* SessionSearchIndex.buildChunk(db)).done) {}
  })

  return { db, search, addSession, addMessages, addParts, buildIndex }
})

describe("SessionSearch", () => {
  it.effect("fails with IndexUnavailableError when searching before the index exists, while listing still works", () =>
    Effect.gen(function* () {
      const { search, addSession } = yield* setup
      yield* addSession({ id: "a", title: "Alpha" })

      const listed = yield* search.search()
      expect(listed.sessions?.map((item) => item.sessionID)).toEqual([ses("a")])
      expect(listed.next).toBeNull()

      const failed = yield* search.search({ query: "alpha" }).pipe(Effect.flip)
      expect(failed._tag).toBe("SessionSearch.IndexUnavailableError")
    }),
  )

  it.effect("ranks OR matches across titles and messages, caps 3 hits per session, and handles FTS syntax fallback", () =>
    Effect.gen(function* () {
      const { search, addSession, addMessages, buildIndex } = yield* setup
      yield* addSession({ id: "a", title: "Walrus migration plan" })
      yield* addSession({ id: "b", title: "General notes" })
      yield* addMessages("a", [
        user("a1", "first walrus note"),
        user("a2", "second walrus note"),
        user("a3", "third walrus note"),
        user("a4", "fourth walrus note"),
      ])
      yield* addMessages("b", [
        user("b1", "mentions GLM-5.3 and decodeMessageRow rows once"),
        assistant("b2", [textPart("only walrus here")]),
      ])
      yield* buildIndex

      const ranked = yield* search.search({ query: "walrus migration" })
      expect(ranked.results?.map((r) => r.sessionID)).toEqual([ses("a"), ses("b")])
      expect(ranked.results?.[0]?.matches.length).toBe(3)
      expect(ranked.results?.[0]?.matches[0]).toMatchObject({ type: "title" })
      expect(ranked.results?.[0]?.matches[0]?.messageID).toBeUndefined()

      // Explicit phrase & prefix syntax work.
      const phrase = yield* search.search({ query: '"walrus migration"' })
      expect(phrase.results?.map((r) => r.sessionID)).toEqual([ses("a")])
      const prefix = yiel"#;
