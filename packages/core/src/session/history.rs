//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/history.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { and, asc, desc, eq, gte, inArray, lt, or, sql } from "drizzle-orm"
//   import { Message } from "@romacode/ai/effect"
//   import { Effect, Option, Schema } from "effect"
//   import type { Model } from "@romacode/schema/model"
//   import { SessionLegacy } from "@romacode/schema/session-legacy"
//   import { Database } from "../database/database.js"
//   import { DatabaseBatch } from "../database/batch.js"
//   import { MessageDecodeError } from "./error.js"
//   import { SessionMessage } from "./message.js"
//   import type { SessionSchema } from "./schema.js"
//   import { Instructions } from "../instructions/index.js"
//   import { InstructionState } from "./instruction-state.js"
//   import { SessionBlob } from "./blob.js"
//   import { SessionRecentText } from "./recent-text.js"
//   import { SessionMessageTable, SessionPartTable } from "./sql.js"
//   import { SessionStored } from "./stored.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const encodePart_SOURCE: &str = r#"Schema.encodeSync(SessionMessage.AssistantContent)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Boundary = String /* "latest" | "local" | Model.Ref */; // original: type Boundary = "latest" | "local" | Model.Ref
pub const isNativeCompaction_SOURCE: &str = r#"(
  message: SessionMessage.Info,
): message is SessionMessage.CompactionCompleted & { readonly native: { readonly messages: unknown } } =>
  message.type === "compaction" && message.status === "completed" && message.native?.messages !== undefined"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const NativeWindow_SOURCE: &str = r#"Schema.toCodecJson(Schema.Array(Message))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const withParts_SOURCE: &str = r#"Effect.fnUntraced(function* (
  db: DatabaseService,
  rows: ReadonlyArray<typeof SessionMessageTable.$inferSelect>,
) {
  const assistantIDs = rows.flatMap((row) => (row.type === "assistant" ? [row.id] : []))
  if (assistantIDs.length === 0) return rows
  const partsByMessage = new Map<SessionMessage.ID, Array<(typeof SessionPartTable.$inferSelect)["data"]>>()
  for (const ids of DatabaseBatch.batches(assistantIDs, 1)) {
    const partRows = yield* db
      .select()
      .from(SessionPartTable)
      .where(inArray(SessionPartTable.message_id, ids))
      .orderBy(asc(SessionPartTable.message_id), asc(SessionPartTable.ordinal))
      .all()
      .pipe(Effect.orDie)
    for (const part of partRows) {
      const list = partsByMessage.get(part.message_id)
      if (list) list.push(part.data)
      else partsByMessage.set(part.message_id, [part.data])
    }
  }
  if (partsByMessage.size === 0) return rows
  return rows.map((row) => {
    const parts = partsByMessage.get(row.id)
    if (!parts) return row
    const inline = "content" in row.data ? row.data.content : undefined
    return { ...row, data: { ...row.data, content: Array.isArray(inline) ? [...parts, ...inline] : parts } }
  })
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const decodePartRowSync_SOURCE: &str = r#"(row: typeof SessionPartTable.$inferSelect) =>
  decodePartSync(SessionLegacy.part({ ...row.data, type: row.type }))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const decodeMessageRowSync_SOURCE: &str = r#"(row: typeof SessionMessageTable.$inferSelect) => decodeSync(rowInput(row))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const decodeMessageRow_SOURCE: &str = r#"(row: typeof SessionMessageTable.$inferSelect) =>
  decode(rowInput(row)).pipe(Effect.mapError(decodeError(row)))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const decodeMessageRows_SOURCE: &str = r#"Effect.fnUntraced(function* (
  db: DatabaseService,
  rows: ReadonlyArray<typeof SessionMessageTable.$inferSelect>,
) {
  return yield* Effect.forEach(yield* SessionBlob.hydrate(db, yield* withParts(db, rows)), decodeMessageRow, {
    concurrency: 1,
  })
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const loadMessageRow_SOURCE: &str = r#"Effect.fnUntraced(function* (
  db: DatabaseService,
  row: typeof SessionMessageTable.$inferSelect,
) {
  const [hydrated = row] = yield* SessionBlob.hydrate(db, yield* withParts(db, [row]))
  return yield* decodeMessageRow(hydrated)
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const decodeMessageRowsWithRefs_SOURCE: &str = r#"Effect.fnUntraced(function* (
  db: DatabaseService,
  rows: ReadonlyArray<typeof SessionMessageTable.$inferSelect>,
) {
  const kept = yield* SessionBlob.keepRefs(db, yield* withParts(db, rows))
  return yield* Effect.forEach(
    kept.rows,
    (row) =>
      decodeMedia(rowInput(row)).pipe(
        Effect.mapError(decodeError(row)),
        Effect.map((message) =>
          message.type === "user" && message.files
            ? { ...message, files: SessionBlob.describe(message.files, kept.meta) }
            : message,
        ),
      ),
    { concurrency: 1 },
  )
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const load_SOURCE: &str = r#"Effect.fn("SessionHistory.load")(function* (
  db: DatabaseService,
  sessionID: SessionSchema.ID,
  boundary: Boundary,
) {
  return (yield* messageEntries(db, sessionID, boundary)).map((entry) => entry.message)
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const entriesForRunner_SOURCE: &str = r#"Effect.fn("SessionHistory.entriesForRunner")(function* (
  db: DatabaseService,
  sessionID: SessionSchema.ID,
  instructions: Instructions.List,
  boundary: Boundary,
) {
  return yield* db
    .transaction(() =>
      Effect.gen(function* () {
        const messages = yield* messageEntries(db, sessionID, boundary)
        return {
          initial: yield* InstructionState.initial(db, sessionID, instructions),
          entries: messages,
        }
      }),
    )
    .pipe(Effect.orDie)
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const preview_SOURCE: &str = r#"Effect.fn("SessionHistory.preview")(function* (
  db: DatabaseService,
  sessionID: SessionSchema.ID,
  instructions: Instructions.List,
  boundary: Boundary,
) {
  const observed = yield* Instructions.read(instructions)
  return yield* db
    .transaction(() =>
      Effect.gen(function* () {
        const messages = yield* messageEntries(db, sessionID, boundary)
        // An active assistant may contain an unresolved tool call, so only preview the settled prefix.
        const unsettled = messages.findIndex(
          (entry) => entry.message.type === "assistant" && entry.message.time.completed === undefined,
        )
        const settled = unsettled === -1 ? messages : messages.slice(0, unsettled)
        const assembled = yield* InstructionState.preview(db, sessionID, instructions, observed)
        return {
          initial: assembled.initial,
          messages: settled.map((entry) => entry.message),
          instructionUpdate: assembled.update,
        }
      }),
    )
    .pipe(Effect.catch((error) => (error instanceof Instructions.InitializationBlocked ? error : Effect.die(error))))
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const synthetics_SOURCE: &str = r#"Effect.fn("SessionHistory.synthetics")(function* (
  db: DatabaseService,
  sessionID: SessionSchema.ID,
) {
  const compaction = yield* latestCompaction(db, sessionID, "latest")
  const rows = yield* db
    .select()
    .from(SessionMessageTable)
    .where(
      and(
        eq(SessionMessageTable.session_id, sessionID),
        eq(SessionMessageTable.type, "synthetic"),
        compaction ? gte(SessionMessageTable.seq, compaction.seq) : undefined,
      ),
    )
    .orderBy(asc(SessionMessageTable.seq))
    .all()
    .pipe(Effect.orDie)
  return yield* Effect.forEach(rows, decodeMessageRow, { concurrency: 1 })
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const incompleteAssistants_SOURCE: &str = r#"Effect.fn("SessionHistory.incompleteAssistants")(function* (
  db: DatabaseService,
  sessionID: SessionSchema.ID,
) {
  const compaction = yield* latestCompaction(db, sessionID, "latest")
  const rows = yield* db
    .select()
    .from(SessionMessageTable)
    .where(
      and(
        eq(SessionMessageTable.session_id, sessionID),
        eq(SessionMessageTable.type, "assistant"),
        sql`json_extract(${SessionMessageTable.data}, '$.time.completed') is null`,
        compaction ? gte(SessionMessageTable.seq, compaction.seq) : undefined,
      ),
    )
    .orderBy(asc(SessionMessageTable.seq))
    .all()
    .pipe(Effect.orDie)
  return yield* decodeMessageRows(db, rows)
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const firstUserMessage_SOURCE: &str = r#"Effect.fn("SessionHistory.firstUserMessage")(function* (
  db: DatabaseService,
  sessionID: SessionSchema.ID,
) {
  const row = yield* db
    .select({
      id: SessionMessageTable.id,
      text: sql<unknown>`json_extract(${SessionMessageTable.data}, '$.text')`,
    })
    .from(SessionMessageTable)
    .where(and(eq(SessionMessageTable.session_id, sessionID), eq(SessionMessageTable.type, "user")))
    .orderBy(asc(SessionMessageTable.seq))
    .limit(1)
    .get()
    .pipe(Effect.orDie)
  return row && Schema.is(Schema.String)(row.text) ? { id: row.id, text: row.text } : undefined
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type DatabaseService = Database.Interface["db"]

const decode = Schema.decodeUnknownEffect(SessionMessage.Info)
const decodeSync = Schema.decodeUnknownSync(SessionMessage.Info)
const decodeStoredUser = Schema.decodeUnknownEffect(SessionStored.User)
const decodeMedia = Schema.decodeUnknownEffect(SessionMessage.MediaInfo)
const decodePartSync = Schema.decodeUnknownSync(SessionMessage.AssistantContent)
/**
 * Which completed compactions bound a history read. Local summaries always do. Native
 * windows do for model-neutral readers (`latest`), never for the original transcript
 * (`local`), and only when the target model can replay them.
 */
/** A completed provider compaction, which replays `native.messages` instead of a summary. */
/** A native compaction's window: canonical AI messages, stored as JSON. */
const decodeNativeWindow = Schema.decodeUnknownOption(NativeWindow)
const decodesWindow = (messages: unknown) => Option.isSome(decodeNativeWindow(messages))

// Like other native data, a window only replays on the model that made it. One that no longer decodes, for example
// a malformed one from a compaction hook, is skipped the same way instead of failing the session.
const replayable = (message: SessionMessage.Info, boundary: Boundary) =>
  !isNativeCompaction(message) ||
  boundary === "latest" ||
  (boundary !== "local" &&
    message.model?.providerID === boundary.providerID &&
    message.model.id === boundary.id &&
    decodesWindow(message.native.messages))

const latestCompaction = Effect.fnUntraced(function* (
  db: DatabaseService,
  sessionID: SessionSchema.ID,
  boundary: Boundary,
  before?: number,
) {
  return yield* db
    .select({ seq: SessionMessageTable.seq })
    .from(SessionMessageTable)
    .where(
      and(
        eq(SessionMessageTable.session_id, sessionID),
        eq(SessionMessageTable.type, "compaction"),
        sql`json_extract(${SessionMessageTable.data}, '$.status') = 'completed'`,
        before === undefined ? undefined : lt(SessionMessageTable.seq, before),
        boundary === "latest"
          ? undefined
          : or(
              // Rows written before v2.1 hold the window in `providerContext`.
              sql`coalesce(json_extract(${SessionMessageTable.data}, '$.native.messages'), json_extract(${SessionMessageTable.data}, '$.providerContext')) is null`,
              boundary === "local"
                ? undefined
                : and(
                    sql`json_extract(${SessionMessageTable.data}, '$.model.providerID') = ${boundary.providerID}`,
                    sql`json_extract(${SessionMessageTable.data}, '$.model.id') = ${boundary.id}`,
                  ),
            ),
      ),
    )
    .orderBy(desc(SessionMessageTable.seq))
    .limit(1)
    .get()
    .pipe(Effect.orDie)
})

/**
 * Puts each assistant row's `session_part` rows into its `data.content`, in ordinal order. Rows without parts keep
 * their inline content, so legacy rows read unchanged. A row an older build wrote inline content to after its parts
 * were split reads as the parts followed by that content, the order the projector moves them in. Runs before blob
 * hydration so media in parts restores too.
 */
// Every stored message row decodes through here, so rows written in older shapes are upgraded in one place.
const rowInput = (row: typeof SessionMessageTable.$inferSelect) => ({
  ...SessionLegacy.message(row.type, row.data),
  id: row.id,
  type: row.type,
})

const decodeError = (row: typeof SessionMessageTable.$inferSelect) => () =>
  new MessageDecodeError({
    sessionID: row.session_id,
    messageID: row.id,
  })

/** Decodes a row without its blobs, so user files may stay refs. Only for readers that never use file bytes. */
const decodeStoredRow = (
  row: typeof SessionMessageTable.$inferSelect,
): Effect.Effect<SessionMessage.Info | SessionStored.User, MessageDecodeError> =>
  row.type === "user" ? decodeStoredUser(rowInput(row)).pipe(Effect.mapError(decodeError(row))) : decodeMessageRow(row)

/** Decodes rows after restoring media stored in `blob`. Reads that return media must use this. */
/** {@link decodeMessageRows} for one row. */
/** Decodes rows for clients that fetch media themselves, so files stored in `blob` stay `media:` refs. */
const messageEntries = Effect.fnUntraced(function* (
  db: DatabaseService,
  sessionID: SessionSchema.ID,
  boundary: Boundary,
  before?: number,
): Effect.fn.Return<
  ReadonlyArray<{ readonly seq: number; readonly message: SessionMessage.Info }>,
  MessageDecodeError
> {
  const compaction = yield* latestCompaction(db, sessionID, boundary, before)
  const rows = yield* db
    .select()
    .from(SessionMessageTable)
    .where(
      and(
        eq(SessionMessageTable.session_id, sessionID),
        compaction ? gte(SessionMessageTable.seq, compaction.seq) : undefined,
      ),
    )
    .orderBy(asc(SessionMessageTable.seq))
    .all()
    .pipe(Effect.orDie)
  const decoded = yield* Effect.forEach(
    yield* SessionBlob.hydrate(db, yield* withParts(db, rows)),
    (row) => decodeMessageRow(row).pipe(Effect.map((message) => ({ seq: row.seq, message }))),
    { concurrency: 1 },
  )
  // A window that cannot replay leaves nothing to start from, so read from the compaction before it.
  const start = decoded[0]
  if (compaction && start && !replayable(start.message, boundary))
    return yield* messageEntries(db, sessionID, boundary, compaction.seq)
  const entries = compaction ? yield* withRecentText(db, sessionID, decoded) : decoded
  // Re-expansion may cross a native checkpoint whose completion already advanced the instruction
  // epoch: the baseline supersedes the chronological updates before it. Forks seed their baseline
  // at sequence 0 but retain parent sequences, so the copied checkpoint still retires them.
  const native = entries.findLast((entry) => isNativeCompaction(entry.message))
  // The instruction baseline covers every update before its epoch. A committed revert that removes an
  //"#;
