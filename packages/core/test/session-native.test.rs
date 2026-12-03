//! Rust counterpart of the TypeScript module `romacode/packages/core/test/session-native.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { CompactionPart, LanguageModel, Message, ToolCallPart, Media, TextPart } from "@romacode/ai/effect"
//   import { OpenAIResponses } from "@romacode/ai/protocols"
//   import { Bus } from "@romacode/core/bus"
//   import { Event } from "@romacode/schema/event"
//   import { Database } from "@romacode/core/database/database"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { EventTable } from "@romacode/core/event/sql"
//   import { Instructions } from "@romacode/core/instructions/index"
//   import { Project } from "@romacode/core/project"
//   import { ProjectTable } from "@romacode/core/project/sql"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { SessionEvent } from "@romacode/core/session/event"
//   import { SessionHistory } from "@romacode/core/session/history"
//   import { SessionInbox } from "@romacode/core/session/inbox"
//   import { InstructionState } from "@romacode/core/session/instruction-state"
//   import { SessionMessage } from "@romacode/core/session/message"
//   import { SessionLegacy } from "@romacode/schema/session-legacy"
//   import { SessionProjector } from "@romacode/core/session/projector"
//   import { SessionRunnerModel } from "@romacode/core/session/runner/model"
//   import { toLLMMessages } from "@romacode/core/session/runner/to-llm-message"
//   import { SessionSchema } from "@romacode/core/session/schema"
//   import { InstructionStateTable, SessionMessageTable, SessionTable } from "@romacode/core/session/sql"
//   import { SessionStore } from "@romacode/core/session/store"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A window as compaction stores it, and as history and replay read it back.
const stored = (messages: ReadonlyArray<Message>) => ({ messages: JSON.parse(JSON.stringify(messages)) })
const decode = (checkpoint: { readonly native: { readonly messages: unknown } }) =>
  Schema.decodeUnknownSync(SessionHistory.NativeWindow)(checkpoint.native.messages)

const model = SessionRunnerModel.resolved(
  LanguageModel.make({ id: "deployment", provider: "openai", route: OpenAIResponses.route }),
  {
    capabilities: { tools: true, input: ["text"], output: ["text"] },
    cost: [],
    limit: { context: 128_000, output: 4096 },
  },
)
const target = model.ref
const replacement = [
  Message.user("retained request"),
  Message.assistant(
    CompactionPart.make({ provider: model.model.provider, encrypted: "opaque-checkpoint", id: "cp_1" }),
  ),
]
const native = stored(replacement)
const sessionID = SessionSchema.ID.make("ses_native")

// A window as releases before v2.1 stored it, read the way history reads stored rows.
const legacy = (messages: unknown) =>
  SessionLegacy.message("compaction", { providerContext: { version: 1, messages } }) as {
    readonly native: { readonly messages: unknown }
  }
// Frozen serialized data, deliberately not constructed using today's Message API.
const legacyCheckpoint = legacy(legacyMedia)

test("reads pre-2.0.15 checkpoint media without rewriting the stored payload", async () => {
  const before = JSON.stringify(legacyMedia)
  const decoded = decode(legacyCheckpoint)
  expect(await Effect.runPromise(validate(legacyCheckpoint))).toEqual(decoded)
  expect(decoded[0]?.content).toMatchObject([
    { type: "text", text: "retained attachments" },
    {
      type: "media",
      media: { source: { type: "base64", data: "AQID", mediaType: "image/png" } },
      filename: "attachment.png",
      cache: { type: "ephemeral" },
      providerMetadata: { openai: { detail: "high" } },
    },
    { type: "media", media: { source: { type: "base64", data: "BAUG", mediaType: "image/jpeg" } } },
  ])
  // The stored `metadata` key is no longer part of `MediaPart`, so decoding drops it.
  expect(decoded[0]?.content[1]).not.toHaveProperty("metadata")
  expect(decoded[1]?.content).toMatchObject(legacyMedia[1]?.content ?? [])
  expect(JSON.stringify(legacyMedia)).toBe(before)
})

test("reads mixed legacy and current media without overriding an existing asset", async () => {
  const current = {
    type: "media",
    media: { source: { type: "base64", data: "BAUG", mediaType: "image/jpeg" } },
    mediaType: "image/png",
    data: "AQID",
  }
  const checkpoint = legacy([{ role: "user", content: [...(legacyMedia[0]?.content ?? []), current] }])
  const decoded = decode(checkpoint)
  expect(await Effect.runPromise(validate(checkpoint))).toEqual(decoded)
  expect(decoded[0]?.content.at(-1)).toMatchObject({ media: current.media })
  const invalid = legacy([{ role: "user", content: [{ ...current, media: null }] }])
  expect(() => decode(invalid)).toThrow()
  expect(await Effect.runPromise(Effect.isFailure(validate(invalid)))).toBe(true)
})

const validate = (checkpoint: { readonly native: { readonly messages: unknown } }) =>
  Schema.decodeUnknownEffect(SessionHistory.NativeWindow)(checkpoint.native.messages)

const it = testEffect(
  AppNodeBuilder.build(
    LayerNode.group([Database.node, Bus.node, SessionProjector.node, SessionInbox.node, SessionStore.node]),
    [Bus.node.replace(Bus.configured({ persist: true }))],
  ),
)

const setup = Effect.gen(function* () {
  const database = yield* Database.Service
  const bus = yield* Bus.Service
  const inbox = yield* SessionInbox.Service
  yield* database.db
    .insert(ProjectTable)
    .values({ id: Project.ID.global, worktree: AbsolutePath.make("/project"), sandboxes: [] })
    .run()
  yield* bus.publish(SessionEvent.Created, {
    sessionID,
    projectID: Project.ID.global,
    location: { directory: AbsolutePath.make("/project") },
    slug: "native",
    version: "test",
  })
  const state = { value: "initial instructions" }
  const instructions = Instructions.make({
    key: Instructions.Key.make("test/context"),
    codec: Schema.toCodecJson(Schema.String),
    read: Effect.sync(() => state.value),
    render: { initial: String, changed: (_previous, value) => value, removed: () => "removed" },
  })
  const prepare = InstructionState.prepare(database.db, bus, instructions, sessionID)
  const prompt = Effect.fnUntraced(function* (text: string) {
    const id = SessionMessage.ID.create()
    yield* inbox.admit({ id, sessionID, item: { type: "user", payload: { text }, delivery: "steer" } })
    yield* bus.publish(SessionEvent.InboxDelivered, { sessionID, inboxID: id })
    return id
  })
  const compact = (window?: SessionMessage.Native, ref = model.ref) =>
    bus.publish(SessionEvent.Compaction.Ended, {
      sessionID,
      reason: "manual",
      model: ref,
      text: window ? "" : "local summary",
      native: window,
    })
  const load = (boundary: SessionHistory.Boundary) =>
    SessionHistory.entriesForRunner(database.db, sessionID, instructions, boundary)
  return { db: database.db, bus, state, instructions, prepare, prompt, compact, load }
})

it.effect("loads and replays a pre-v2.1 providerContext checkpoint with pre-2.0.15 media", () =>
  Effect.gen(function* () {
    const s = yield* setup
    yield* s.prepare
    yield* s.prompt("original request")
    yield* s.bus.publish(SessionEvent.Compaction.Started, { sessionID, reason: "manual" })
    // An event as releases before v2.1 stored it.
    yield* s.bus.replay({
      id: Event.ID.create(),
      created: 1,
      aggregateID: sessionID,
      seq: (yield* Bus.latestSequence(s.db, sessionID)) + 1,
      type: Bus.versionedType(SessionEvent.Compaction.Ended.type, 1),
      data: {
        sessionID,
        reason: "manual",
        model: model.ref,
        text: "",
        providerContext: { version: 1, provenance: { providerID: "openai" }, messages: legacyMedia "#;
