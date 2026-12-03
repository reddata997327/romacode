//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/blob.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createHash } from "node:crypto"
//   import { and, eq, exists, gte, inArray, notExists, type SQL, sql } from "drizzle-orm"
//   import { Cause, Context, Effect, Option, Schema } from "effect"
//   import { map } from "effect/Array"
//   import type { Attachment, FileAttachment } from "@romacode/schema/prompt"
//   import type { Tool } from "@romacode/schema/tool"
//   import { DatabaseBatch } from "../database/batch.js"
//   import type { Database } from "../database/database.js"
//   import { Flag } from "../flag.js"
//   import type { Instance } from "../instance/service.js"
//   import type { SessionMessage } from "./message.js"
//   import type { SessionSchema } from "./schema.js"
//   import { BlobRefTable, BlobTable, SessionInboxTable, SessionMessageTable } from "./sql.js"
//   import { SessionStored } from "./stored.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const hydrate_SOURCE: &str = r#"Effect.fnUntraced(function* (db: DatabaseService, rows: ReadonlyArray<MessageRow>) {
  const hashes = new Set<string>()
  for (const row of rows) collect(row.data, hashes)
  if (hashes.size === 0) return rows
  const blobs = yield* load(db, hashes)
  return rows.map((row) =>
    rewriteMessage(
      row,
      (file) => inlineFile(file, blobs),
      (item) => inlineToolItem(item, blobs),
    ),
  )
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const hydrateInbox_SOURCE: &str = r#"Effect.fnUntraced(function* (db: DatabaseService, rows: ReadonlyArray<InboxRow>) {
  const hashes = new Set<string>()
  for (const row of rows) collect(row.payload, hashes)
  if (hashes.size === 0) return rows
  const blobs = yield* load(db, hashes)
  return rows.map((row) => rewriteInbox(row, (file) => inlineFile(file, blobs)))
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Meta {
    pub bytes: f64,
    pub width: String /* number | null */,
    pub height: String /* number | null */,
}
pub const keepRefs_SOURCE: &str = r#"Effect.fnUntraced(function* (db: DatabaseService, rows: ReadonlyArray<MessageRow>) {
  const hashes = new Set<string>()
  for (const row of rows) collect(row.data, hashes)
  const meta = yield* loadMeta(db, hashes)
  return { rows: rows.map((row) => rewriteMessage(row, keepFile(meta), keepToolItem(meta))), meta }
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const keepInboxRefs_SOURCE: &str = r#"Effect.fnUntraced(function* (db: DatabaseService, rows: ReadonlyArray<InboxRow>) {
  const hashes = new Set<string>()
  for (const row of rows) collect(row.payload, hashes)
  const meta = yield* loadMeta(db, hashes)
  return { rows: rows.map((row) => rewriteInbox(row, keepFile(meta))), meta }
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns Attachment[]).
pub fn describe(_files: String /* ReadonlyArray<Attachment> */, _meta: String /* ReadonlyMap<string */, _Meta_: String) {
    // return files.map((file) => {
    //     if (!("uri" in file)) return file
    //     const blob = meta.get(SessionStored.refHash(file.uri))
    //     if (!blob) return file
    //     return {
    //       ...file,
    //       bytes: blob.bytes,
    //       ...(blob.width === null ? {} : { width: blob.width }),
    //       ...(blob.height === null ? {} : { height: blob.height }),
    //     }
    //   })
}
pub const read_SOURCE: &str = r#"Effect.fnUntraced(function* (db: DatabaseService, hash: string) {
  const blob = yield* db
    .select({ mime: BlobTable.mime, data: BlobTable.data })
    .from(BlobTable)
    .where(
      and(
        eq(BlobTable.hash, hash),
        exists(
          db
            .select({ one: sql`1` })
            .from(BlobRefTable)
            .where(eq(BlobRefTable.hash, BlobTable.hash)),
        ),
      ),
    )
    .get()
    .pipe(Effect.orDie)
  return blob && { mime: blob.mime, data: view(blob.data) }
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const hashBytes_SOURCE: &str = r#"(raw: Uint8Array) => createHash("sha256").update(raw).digest("hex")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Owner {
    pub sessionID: String /* SessionSchema.ID */,
    pub messageID: String /* SessionMessage.ID */,
    pub seq: f64,
}
pub const enabled_SOURCE: &str = r#"Effect.gen(function* () {
  const flag = yield* Effect.serviceOption(Flag.Service)
  if (Option.isNone(flag)) return false
  return yield* flag.value.enabled("media_blob")
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const enabledFor_SOURCE: &str = r#"(instances: Instance.Interface, session: SessionSchema.Info): Effect.Effect<boolean> =>
  Flag.enabled("media_blob").pipe(
    instances.provide(session),
    Effect.catchCause((cause) =>
      Cause.hasInterrupts(cause)
        ? Effect.failCause(Cause.fromReasons<never>(cause.reasons.filter(Cause.isInterruptReason)))
        : Effect.logWarning("could not resolve experimental.media_blob"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ForkMedia_SOURCE: &str = r#"Context.Reference<boolean>("@romacode/SessionBlob/ForkMedia", { defaultValue: () => false })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const save_SOURCE: &str = r#"Effect.fnUntraced(function* (
  db: DatabaseService,
  blobs: ReadonlyArray<typeof BlobTable.$inferInsert>,
) {
  for (const batch of DatabaseBatch.insertBatches(BlobTable, blobs))
    yield* db.insert(BlobTable).values(batch).onConflictDoNothing().run().pipe(Effect.orDie)
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const externalizePayload_SOURCE: &str = r#"Effect.fnUntraced(function* <
  T extends { readonly files?: ReadonlyArray<SessionStored.File> },
>(db: DatabaseService, input: T): Effect.fn.Return<T> {
  if (input.files === undefined || !(yield* enabled)) return input
  const pending: Pending = new Map()
  const files = input.files.map((file) => fileRef(pending, file))
  if (pending.size === 0) return input
  yield* save(db, [...pending.values()])
  return { ...input, files }
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const externalize_SOURCE: &str = r#"Effect.fnUntraced(function* (
  db: DatabaseService,
  message: SessionMessage.Info | SessionStored.User,
) {
  if (message.type === "user") return yield* externalizePayload(db, message)
  if (message.type !== "assistant" || !(yield* enabled)) return message
  const pending: Pending = new Map()
  const content = message.content.map((part) => toolPartRefs(pending, part))
  if (pending.size === 0) return message
  yield* save(db, [...pending.values()])
  return { ...message, content }
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const externalizePart_SOURCE: &str = r#"Effect.fnUntraced(function* (db: DatabaseService, part: AssistantPart) {
  if (!(yield* enabled)) return part
  const pending: Pending = new Map()
  const stored = toolPartRefs(pending, part)
  if (pending.size === 0) return part
  yield* save(db, [...pending.values()])
  return stored
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn split(_data: T) {
    // const pending: Pending = new Map()
    //   const stored = (
    //     "files" in data && data.files?.some((file) => !isFileRef(file))
    //       ? { ...data, files: data.files.map((file) => fileRef(pending, file)) }
    //       : "content" in data
    //         ? { ...data, content: data.content.map((part) => storedPartRefs(pending, part)) }
    //         : "type" in data && data.type === "tool"
    //           ? storedPartRefs(pending, data)
    //           : data
    //   ) as T
    //   const result = pending.size > 0 ? stored : data
    //   return { data: result, moved: pending.size > 0, blobs: [...pending.values()], hashes: hashesOf(result) }
}
pub const externalizeRow_SOURCE: &str = r#"Effect.fnUntraced(function* (db: DatabaseService, data: MessageRow["data"]) {
  const result = split(data)
  if (!result.moved) return data
  yield* save(db, result.blobs)
  return result.data
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const recordRefs_SOURCE: &str = r#"Effect.fnUntraced(function* (db: DatabaseService, owner: Owner, data: Refs) {
  yield* recordHashes(db, owner, hashesOf(data))
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const recordHashes_SOURCE: &str = r#"Effect.fnUntraced(function* (
  db: DatabaseService,
  owner: Owner,
  hashes: ReadonlySet<string>,
) {
  // A ref whose blob is already gone keeps nothing alive"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const syncRefs_SOURCE: &str = r#"Effect.fnUntraced(function* (db: DatabaseService, owner: Owner, data: Refs) {
  yield* recordRefs(db, owner, data)
  const present = hashesOf(data)
  const own = [eq(BlobRefTable.session_id, owner.sessionID), eq(BlobRefTable.message_id, owner.messageID)] as const
  if (present.size === 0) return yield* release(db, ...own)
  const stale = (yield* db
    .select({ hash: BlobRefTable.hash })
    .from(BlobRefTable)
    .where(and(...own))
    .all()
    .pipe(Effect.orDie)).flatMap((ref) => (present.has(ref.hash) ? [] : [ref.hash]))
  for (const batch of DatabaseBatch.batches(stale, 1, own.length))
    yield* release(db, ...own, inArray(BlobRefTable.hash, batch))
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const releaseMessage_SOURCE: &str = r#"(db: DatabaseService, sessionID: SessionSchema.ID, messageID: SessionMessage.ID) =>
  release(db, eq(BlobRefTable.session_id, sessionID), eq(BlobRefTable.message_id, messageID))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const releaseFrom_SOURCE: &str = r#"(db: DatabaseService, sessionID: SessionSchema.ID, seq: number) =>
  release(db, eq(BlobRefTable.session_id, sessionID), gte(BlobRefTable.seq, seq))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const releaseSession_SOURCE: &str = r#"(db: DatabaseService, sessionID: SessionSchema.ID) =>
  release(db, eq(BlobRefTable.session_id, sessionID))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type DatabaseService = Database.Interface["db"]
type MessageRow = typeof SessionMessageTable.$inferSelect
type InboxRow = typeof SessionInboxTable.$inferSelect
type Part = Extract<MessageRow["data"], { readonly content: unknown }>["content"][number]
/** Base64 bytes by blob hash. */
type Blobs = ReadonlyMap<string, string>

const isFileRef = Schema.is(SessionStored.FileRef)
const isToolFileRef = Schema.is(SessionStored.ToolFileRef)

const toolItems = (part: Part): ReadonlyArray<Tool.Content> =>
  part.type === "tool" && (part.state.status === "completed" || part.state.status === "error")
    ? (part.state.content ?? [])
    : []

/** A stored row, one `session_part` row, or the `session_part` rows of one assistant message. */
type Refs = MessageRow["data"] | InboxRow["payload"] | Part | { readonly content: ReadonlyArray<Part> }

function collect(data: Refs, hashes: Set<string>) {
  if ("files" in data)
    for (const file of data.files ?? []) if (isFileRef(file)) hashes.add(SessionStored.refHash(file.uri))
  // A corrupt row's non-array content is left for decoding to reject.
  if ("content" in data && Array.isArray(data.content))
    for (const part of data.content)
      for (const item of toolItems(part)) if (isToolFileRef(item)) hashes.add(SessionStored.refHash(item.uri))
  if ("type" in data && data.type === "tool")
    for (const item of toolItems(data)) if (isToolFileRef(item)) hashes.add(SessionStored.refHash(item.uri))
}

/** A ref whose blob is gone reads as this text, so clients and the model never see a bare ref. */
const unavailable = (mime: string, name?: string) =>
  `[media unavailable: ${name === undefined ? mime : `${name} (${mime})`}]`

function unavailableFile(file: SessionStored.FileRef): FileAttachment {
  const { uri: _, ...rest } = file
  return { ...rest, data: Buffer.from(unavailable(file.mime, file.name)).toString("base64"), mime: "text/plain" }
}

const unavailableToolItem = (item: Tool.Content & { readonly type: "file" }): Tool.Content => ({
  type: "text",
  text: unavailable(item.mime, item.name),
})

function inlineFile(file: SessionStored.File, blobs: Blobs): SessionStored.File {
  if (!isFileRef(file)) return file
  const data = blobs.get(SessionStored.refHash(file.uri))
  if (data === undefined) return unavailableFile(file)
  const { uri: _, ...rest } = file
  return { ...rest, data }
}

function inlineToolItem(item: Tool.Content, blobs: Blobs): Tool.Content {
  if (!isToolFileRef(item)) return item
  const data = blobs.get(SessionStored.refHash(item.uri))
  if (data === undefined) return unavailableToolItem(item)
  return { ...item, uri: `data:${item.mime};base64,${data}` }
}

/** Rewrites the ref files in a message row, returning the row itself when it names none. */
function rewriteMessage(
  row: MessageRow,
  file: (file: SessionStored.File) => SessionStored.File,
  item: (item: Tool.Content) => Tool.Content,
): MessageRow {
  const data = row.data
  if ("files" in data && data.files?.some(isFileRef)) return { ...row, data: { ...data, files: data.files.map(file) } }
  if ("content" in data && data.content.some((part) => toolItems(part).some(isToolFileRef)))
    return {
      ...row,
      data: {
        ...data,
        content: data.content.map((part): Part => {
          if (part.type !== "tool" || (part.state.status !== "completed" && part.state.status !== "error")) return part
          const content = part.state.content
          if (!content?.some(isToolFileRef)) return part
          return { ...part, state: { ...part.state, content: map(content, item) } }
        }),
      },
    }
  return row
}

function rewriteInbox(row: InboxRow, file: (file: SessionStored.File) => SessionStored.File): InboxRow {
  const payload = row.payload
  if (!("files" in payload) || !payload.files?.some(isFileRef)) return row
  return { ...row, payload: { ...payload, files: payload.files.map(file) } }
}

const load = Effect.fnUntraced(function* (db: DatabaseService, hashes: ReadonlySet<string>) {
  const blobs = new Map<string, string>()
  for (const batch of DatabaseBatch.batches([...hashes], 1)) {
    const found = yield* db
      .select({ hash: BlobTable.hash, data: BlobTable.data })
      .from(BlobTable)
      .where(inArray(BlobTable.hash, batch))
      .all()
      .pipe(Effect.orDie)
    for (const blob of found) blobs.set(blob.hash, view(blob.data).toString("base64"))
  }
  return blobs
})

const view = (data: Uint8Array) =>
  Buffer.isBuffer(data) ? data : Buffer.from(data.buffer, data.byteOffset, data.byteLength)

/** Restores inline media for the refs in `session_message` rows. Rows without refs are returned untouched. */
/** Restores inline media for the refs in `session_inbox` rows. Rows without refs are returned untouched. */
/** What a client that fetches bytes itself learns about a blob. */


/**
 * For clients that fetch media themselves: refs stay in `rows`, except those whose blob is gone or not referenced (the media route only serves referenced blobs), which become the
 * same unavailable placeholder {@link hydrate} gives. Returns the size and dimensions of every blob still named.
 */
/** {@link keepRefs} for inbox rows. */
const loadMeta = Effect.fnUntraced(function* (db: DatabaseService, hashes: ReadonlySet<string>) {
  const meta = new Map<string, Meta>()
  for (const batch of DatabaseBatch.batches([...hashes], 1)) {
    const found = yield* db
      .select({ hash: BlobTable.hash, bytes: BlobTable.bytes, width: BlobTable.width, height: BlobTable.height })
      .from(BlobTable)
      .where(
        and(
          inArray(BlobTable.hash, batch),
          exists(
            db
              .select({ one: sql`1` })
              .from(BlobRefTable)
              .where(eq(BlobRefTable.hash, BlobTable.hash)),
          ),
        ),
      )
      .all()
      .pipe(Effect.orDie)
    for (const { hash, ...rest } of found) meta.set(hash, rest)
  }
  return meta
})

const keepFile =
  (meta: ReadonlyMap<string, Meta>) =>
  (file: SessionS"#;
