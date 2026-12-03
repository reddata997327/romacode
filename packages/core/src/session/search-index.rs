//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/search-index.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { eq, sql } from "drizzle-orm"
//   import { Cause, Effect, Option, Predicate, Schema } from "effect"
//   import { isSqlError } from "effect/sql/SqlError"
//   import type { Database } from "../database/database.js"
//   import { KVTable } from "../kv/sql.js"
//   import { SessionMessage } from "./message.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Version: i64 = 1;
#[derive(Debug, Clone, PartialEq)]
pub enum Layout {
    Compact,
    Text,
}
impl Layout {
    pub fn as_str(&self) -> &'static str {
        match self {
            Layout::Compact => "compact",
            Layout::Text => "text",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MessageTypesItem {
    pub user: String,
    pub assistant: String,
    pub compaction: String,
    pub agent_switched: String,
    pub model_switched: String,
    pub location_switched: String,
    pub synthetic: String,
    pub system: String,
    pub skill: String,
    pub shell: String,
    pub idle: String,
}

pub fn MessageTypes() -> Vec<MessageTypesItem> {
    vec![
        MessageTypesItem { user: "true", assistant: "true", compaction: "true", agent_switched: "false", model_switched: "false", location_switched: "false", synthetic: "false", system: "false", skill: "false", shell: "false", idle: "false" },
    ]
}
pub const MaxText_SOURCE: &str = r#"64 * 1024"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MaxChunkBytes_SOURCE: &str = r#"1024 * 1024"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ChunkLimit: i64 = 50;
pub const State_SOURCE: &str = r#"Schema.Struct({
  version: Schema.Number,
  layout: Schema.Literals(["compact", "text"]),
  status: Schema.Literals(["building", "done", "failed"]),
  /** Titles go first, ascending ID (newest first)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type State = String /* typeof State.Type */; // original: type State = typeof State.Type
pub type Ensured = String /* | { readonly status: "newer" }
  | { readonly status: "unsupported" */; // original: type Ensured = | { readonly status: "newer" }
  | { readonly status: "unsupported"
pub const ensure_SOURCE: &str = r#"Effect.fn("SessionSearchIndex.ensure")(function* (
  db: DatabaseService,
): Effect.fn.Return<Ensured> {
  const objects = yield* db
    .all<{
      name: string
    }>(
      sql`SELECT name FROM sqlite_master WHERE name GLOB 'session_search*' AND type IN ('table', 'view', 'trigger')`,
    )
    .pipe(Effect.orDie)
  const names = new Set(objects.map((object) => object.name))
  const unsupported = yield* probe(db, names.has("session_search"))
  if (unsupported) return { status: "unsupported", reason: unsupported }
  const before = yield* readState(db).pipe(Effect.orDie)
  if (before && before.version > Version) return { status: "newer" }
  if (current(before) && expected(before.layout).every((name) => names.has(name)))
    return { status: "ready", state: before }
  // An index this version built keeps its layout while this SQLite can still create it.
  const kept = current(before) && (yield* creatable(db, before.layout)) === undefined ? before.layout : undefined
  const layout = kept ?? (yield* pick(db))
  if (typeof layout !== "string") return { status: "unsupported", reason: layout.reason }
  return yield* immediate(
    db,
    Effect.gen(function* () {
      // Another server may have rebuilt it meanwhile.
      const state = yield* readState(db)
      if (state && state.version > Version) return { status: "newer" } as const
      const present = new Set(
        (yield* db.all<{ name: string }>(sql`SELECT name FROM sqlite_master WHERE name GLOB 'session_search*'`)).ma ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const buildChunk_SOURCE: &str = r#"Effect.fn("SessionSearchIndex.buildChunk")(function* (
  db: DatabaseService,
  options: { readonly limit?: number"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const fail_SOURCE: &str = r#"(db: DatabaseService, error: string) =>
  update(db, (state) => (state.status === "building" ? { ...state, status: "failed", error } : undefined))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const retry_SOURCE: &str = r#"(db: DatabaseService) =>
  update(db, (state) =>
    state.status === "failed"
      ? { ...state, status: "building", phase: "titles", after: undefined, processed: 0, skipped: 0, error: undefined }
      : undefined,
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const state_SOURCE: &str = r#"(db: DatabaseService) => readState(db).pipe(Effect.orDie)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const isBusy_SOURCE: &str = r#"(cause: Cause.Cause<unknown>) => {
  const code = primaryCode(sqlError(Cause.squash(cause))?.reason)
  return code === 5 || code === 6
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const foldText_SOURCE: &str = r#"(value: string) =>
  Folds.reduce((text, [from, to]) => text.replaceAll(from, to), value)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const isQueryError_SOURCE: &str = r#"(error: unknown) => {
  const native = sqlError(error)?.reason
  return native?._tag === "UnknownError" && primaryCode(native) === 1
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const current_SOURCE: &str = r#"(state: { readonly version: number } | undefined): state is State =>
  state?.version === Version && "status" in state"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * A full-text index of session titles and message text that SQLite maintains itself. Triggers on the source tables
 * reindex changed rows from the `session_search_source` view, so the extraction rules live in one place and no process
 * has to keep up. The `compact` layout is a contentless FTS5 table that removes entries by rowid (contentless_delete,
 * SQLite 3.43+). Older SQLite (e.g. macOS 13's) needs the indexed text to remove an entry, so the `text` layout keeps
 * it in `session_search_document`, at about three times the size. Nothing here uses `->>`: SQLite before 3.38 could not
 * even open a schema containing it.
 */

type DatabaseService = Database.Interface["db"]

/** Bump when the columns, tokenizer, triggers or extracted text change, so {@link ensure} rebuilds. */
/** Whether each message type's text is indexed. A new type fails typecheck here until it is decided. */
/** Characters indexed per column. Longer text is nearly always a pasted log or file; its start is enough to find it. */
/** Stored bytes a build chunk reads at most, beyond its first message. */
 then messages, descending ID (newest first). */
  phase: Schema.Literals(["titles", "messages"]),
  after: Schema.optional(Schema.String),
  /** Sessions and messages visited, of `total` counted when the build started. */
  processed: Schema.Number,
  total: Schema.Number,
  skipped: Schema.Number,
  error: Schema.optional(Schema.String),
})
 readonly reason: string }
  | { readonly status: "ready"; readonly state: State }

/**
 * Creates the index and its triggers, or recreates them when the version is older or an object is gone, and starts a
 * build. An index from a newer version is left alone so two versions sharing a database don't keep rebuilding it.
 */
/**
 * Indexes the next chunk of the build and advances the cursor in the same IMMEDIATE transaction, so concurrent servers
 * share one cursor. Titles are indexed 50 at a time; messages also stop at {@link MaxChunkBytes} of stored rows, the
 * first always fitting. `skip` passes the next row without indexing it, for a row that fails on its own.
 */
 readonly skip?: boolean } = {},
) {
  const limit = options.limit ?? ChunkLimit
  return yield* immediate(
    db,
    Effect.gen(function* () {
      const state = yield* readState(db)
      if (!current(state) || state.status !== "building") return { done: true }
      const counted = (visited: number) =>
        options.skip
          ? { processed: state.processed + visited, skipped: state.skipped + visited }
          : { processed: state.processed + visited }
      if (state.phase === "titles") {
        // Session IDs descend over time, so ascending order is newest first.
        const after = state.after === undefined ? sql`1 = 1` : sql`id > ${state.after}`
        const rows = yield* db.all<{ id: string }>(
          sql`SELECT id FROM session_v2 WHERE ${after} ORDER BY id LIMIT ${limit}`,
        )
        const last = rows.at(-1)?.id
        if (rows.length > 0 && !options.skip)
          yield* reindexBatch(
            db,
            state.layout,
            rows.map((row) => ({ id: row.id, session: row.id })),
          )
        yield* writeState(db, {
          ...state,
          ...counted(rows.length),
          ...(rows.length < limit ? { phase: "messages", after: undefined } : { after: last }),
        })
        return { done: false }
      }
      // Message IDs ascend over time, so descending order is newest first. `octet_length` reads only the record
      // header but needs SQLite 3.43+, like the compact layout.
      const size = sql.raw(state.layout === "compact" ? "octet_length" : "length")
      const before = state.after === undefined ? sql`1 = 1` : sql`id < ${state.after}`
      const candidates = yield* db.all<{ id: string; session: string; indexed: number; bytes: number }>(sql`
        SELECT message.id, message.session_id AS session,
          CASE WHEN message.type IN (${sql.raw(Indexed)}) THEN 1 ELSE 0 END AS indexed,
          CASE WHEN message.type IN (${sql.raw(Indexed)}) THEN ${size}(message.data) + coalesce((
            SELECT sum(${size}(part.data)) FROM session_part AS part WHERE part.message_id = message.id
          ), 0) ELSE 0 END AS bytes
        FROM session_message AS message WHERE ${before}
        ORDER BY message.id DESC LIMIT ${limit}
      `)
      const picked = budget(candidates)
      const last = picked.at(-1)?.id
      const indexed = picked.filter((row) => row.indexed === 1)
      if (indexed.length > 0 && !options.skip) yield* reindexBatch(db, state.layout, indexed)
      const done = last === undefined || (candidates.length < limit && picked.length === candidates.length)
      yield* writeState(db, { ...state, ...counted(picked.length), ...(done ? { status: "done" } : { after: last }) })
      return { done }
    }),
  )
})

/** Marks the build failed for this version, so it is not retried until the version changes or {@link retry}. */
/**
 * Restarts a failed build from the beginning: rows skipped just before it failed were probably victims of the same
 * failure. Reindexing replaces existing entries, so the index stays usable meanwhile.
 */
/**
 * SQLITE_BUSY or SQLITE_LOCKED: another connection held the write lock past busy_timeout. Worth waiting out, unlike a
 * failing row.
 */
const Columns = "title, summary, user_text, assistant_text"
const Tokenizer = "tokenize='porter unicode61 remove_diacritics 2'"
const Indexed = Object.entries(MessageTypes)
  .filter((entry) => entry[1])
  .map((entry) => `'${entry[0]}'`)
  .join(", ")

/**
 * Letters the tokenizer's remove_diacritics leaves alone because they aren't a base letter plus a mark, as in Lucene's
 * ASCII folding: "hóa đơn" is indexed as "hoa don". A search has to fold its words the same way.
 */
const Folds = [
  ["đ", "d"],
  ["Đ", "D"],
  ["ð", "d"],
  ["Ð", "D"],
  ["ł", "l"],
  ["Ł", "L"],
  ["ø", "o"],
  ["Ø", "O"],
  ["ħ", "h"],
  ["Ħ", "H"],
  ["ı", "i"],
  ["ŋ", "n"],
  ["Ŋ", "N"#;
