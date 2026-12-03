//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/search.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { and, asc, desc, eq, gt, inArray, isNull, lt, sql, type SQL } from "drizzle-orm"
//   import { Context, DateTime, Effect, Layer, Schema } from "effect"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { optional } from "@romacode/schema/schema"
//   import { Project } from "@romacode/schema/project"
//   import { Session } from "@romacode/schema/session"
//   import type { Tool } from "@romacode/schema/tool"
//   import { Database } from "../database/database.js"
//   import { SessionHistory } from "./history.js"
//   import { SessionMessage } from "./message.js"
//   import { SessionSearchIndex } from "./search-index.js"
//   import { SessionMessageTable, SessionTable } from "./sql.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct IndexUnavailableError {
}

impl IndexUnavailableError {
}
#[derive(Debug, Clone, Default)]
pub struct SessionNotFoundError {
}

impl SessionNotFoundError {
}
#[derive(Debug, Clone, Default)]
pub struct MessageNotFoundError {
}

impl MessageNotFoundError {
}
pub type Error = String /* IndexUnavailableError | SessionNotFoundError | MessageNotFoundError */; // original: type Error = IndexUnavailableError | SessionNotFoundError | MessageNotFoundError
pub const SessionSummary_SOURCE: &str = r#"Schema.Struct({
  sessionID: Session.ID,
  title: Schema.String,
  directory: Schema.String,
  created: Schema.String,
  updated: Schema.String,
  parentID: Session.ID.pipe(optional),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type SessionSummary = String /* typeof SessionSummary.Type */; // original: type SessionSummary = typeof SessionSummary.Type
pub const Match_SOURCE: &str = r#"Schema.Struct({
  messageID: SessionMessage.ID.pipe(optional),
  type: Schema.String,
  time: Schema.String,
  snippet: Schema.String,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Match = String /* typeof Match.Type */; // original: type Match = typeof Match.Type
pub const SearchResult_SOURCE: &str = r#"Schema.Struct({
  sessionID: Session.ID,
  title: Schema.String,
  directory: Schema.String,
  created: Schema.String,
  updated: Schema.String,
  parentID: Session.ID.pipe(optional),
  matches: Schema.Array(Match),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type SearchResult = String /* typeof SearchResult.Type */; // original: type SearchResult = typeof SearchResult.Type
pub const SearchOutput_SOURCE: &str = r#"Schema.Struct({
  next: Schema.NullOr(Schema.Number).pipe(optional),
  results: Schema.Array(SearchResult).pipe(optional),
  sessions: Schema.Array(SessionSummary).pipe(optional),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type SearchOutput = String /* typeof SearchOutput.Type */; // original: type SearchOutput = typeof SearchOutput.Type
pub const CallDetail_SOURCE: &str = r#"Schema.Struct({
  name: Schema.String,
  status: Schema.String,
  error: Schema.String.pipe(optional),
  input: Schema.String.pipe(optional),
  output: Schema.String.pipe(optional),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CallDetail = String /* typeof CallDetail.Type */; // original: type CallDetail = typeof CallDetail.Type
pub const ReadMessage_SOURCE: &str = r#"Schema.Struct({
  messageID: SessionMessage.ID,
  type: Schema.String,
  time: Schema.String,
  text: Schema.String.pipe(optional),
  calls: Schema.Array(Schema.Union([Schema.String, CallDetail])).pipe(optional),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ReadMessage = String /* typeof ReadMessage.Type */; // original: type ReadMessage = typeof ReadMessage.Type
pub const ReadOutput_SOURCE: &str = r#"Schema.Struct({
  session: SessionSummary,
  older: SessionMessage.ID.pipe(optional),
  newer: SessionMessage.ID.pipe(optional),
  messages: Schema.Array(ReadMessage),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ReadOutput = String /* typeof ReadOutput.Type */; // original: type ReadOutput = typeof ReadOutput.Type
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SearchInput {
    pub query: Option<String>,
    pub projectID: Option<String /* Project.ID */>,
    pub sessionID: Option<String /* Session.ID */>,
    pub directory: Option<String>,
    pub subagents: Option<bool>,
    pub offset: Option<f64>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReadInput {
    pub sessionID: String /* Session.ID */,
    pub messageID: Option<String /* SessionMessage.ID */>,
    pub direction: Option<String /* "around" | "before" | "after" */>,
    pub full: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub search: String /* (input?: SearchInput) => Effect.Effect<SearchOutput, IndexUnavailableError> */,
    pub read: String /* (input: ReadInput) => Effect.Effect<ReadOutput, SessionNotFoundError | MessageNotFoundError> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const layer_SOURCE: &str = r#"Layer.effect(
  Service,
  Effect.gen(function* () {
    const db = (yield* Database.Service).db

    const search = Effect.fn("SessionSearch.search")(function* (input: SearchInput = {}) {
      const query = input.query?.trim()
      if (!query) return yield* listSessions(db, input)
      return yield* searchSessions(db, { ...input, query })
    })

    const read = Effect.fn("SessionSearch.read")(function* (input: ReadInput) {
      return yield* readSession(db, input)
    })

    return Service.of({ search, read })
  }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"makeGlobalNode({
  service: Service,
  layer,
  deps: [Database.node],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type DatabaseService = Database.Interface["db"]

/** Characters of context on each side of a snippet's match. */
const SNIPPET_CONTEXT = 120
/** Characters of a tool's input shown in its one-line summary. Full text goes through the tool output limit. */
const TOOL_SUMMARY_INPUT = 120
const MAX_MATCHES_PER_SESSION = 3

const VISIBLE_TYPES = ["user", "assistant", "compaction", "shell", "synthetic", "skill"] as const
const VISIBLE_WITH_SYSTEM = [...VISIBLE_TYPES, "system"] as const

,
) {
  override get message() {
    return this.reason
  }
}

,
) {
  override get message() {
    return `Session not found: ${this.sessionID}`
  }
}

,
) {
  override get message() {
    return `Message ${this.messageID} not found in session ${this.sessionID}`
  }
}

// The cursors come before messages, so they survive when a long page is cut at the tool output limit.








const listSessions = Effect.fnUntraced(function* (
  db: DatabaseService,
  input: SearchInput,
): Effect.fn.Return<SearchOutput> {
  const limit = clamp(input.limit ?? 20, 1, 100)
  const offset = Math.max(0, input.offset ?? 0)
  const conditions = sessionConditions({
    sessionID: input.sessionID,
    projectID: input.sessionID ? undefined : input.projectID,
    directory: input.directory,
    subagents: input.sessionID ? true : (input.subagents ?? false),
  })
  const rows = yield* db
    .select()
    .from(SessionTable)
    .where(conditions.length > 0 ? and(...conditions) : undefined)
    .orderBy(desc(SessionTable.time_updated), desc(SessionTable.id))
    .limit(limit + 1)
    .offset(offset)
    .all()
    .pipe(Effect.orDie)
  return {
    sessions: rows.slice(0, limit).map(toSummary),
    next: rows.length > limit ? offset + limit : null,
  }
})

const searchSessions = Effect.fnUntraced(function* (
  db: DatabaseService,
  input: SearchInput & { readonly query: string },
): Effect.fn.Return<SearchOutput, IndexUnavailableError> {
  const folded = SessionSearchIndex.foldText(input.query)
  const fallback = plainOrQuery(folded)
  if (!fallback) return { results: [] }

  const limit = clamp(input.limit ?? 5, 1, 20)
  const hitLimit = Math.min(400, Math.max(100, limit * 20))
  const filters = sessionConditions({
    sessionID: input.sessionID,
    projectID: input.sessionID ? undefined : input.projectID,
    directory: input.directory,
    subagents: input.sessionID ? true : (input.subagents ?? true),
  })
  const runMatch = (expression: string) =>
    db.all<{ source_id: string; session_id: string; score: number }>(sql`
      SELECT d.source_id AS source_id, d.session_id AS session_id,
        bm25(session_search, 3.0, 2.0, 1.5, 1.0) AS score
      FROM session_search
      JOIN session_search_document AS d ON d.id = session_search.rowid
      JOIN session_v2 ON session_v2.id = d.session_id
      WHERE session_search MATCH ${expression}${filters.length > 0 ? sql` AND ${and(...filters)}` : sql``}
      ORDER BY score
      LIMIT ${hitLimit}
    `)

  const raw = hasFtsSyntax(folded) ? folded : fallback
  const hits = yield* runMatch(raw).pipe(
    Effect.catch((error) => {
      if (!SessionSearchIndex.isQueryError(error)) return Effect.die(error)
      if (raw !== fallback) {
        return runMatch(fallback).pipe(
          Effect.catch((retryError) => {
            if (!SessionSearchIndex.isQueryError(retryError)) return Effect.die(retryError)
            return Effect.fail(new IndexUnavailableError({ reason: "Session search index is unavailable." }))
          }),
        )
      }
      return Effect.fail(new IndexUnavailableError({ reason: "Session search index is unavailable." }))
    }),
  )

  const grouped = new Map<Session.ID, string[]>()
  for (const hit of hits) {
    const sessionID = Session.ID.make(hit.session_id)
    const list = grouped.get(sessionID)
    if (list) {
      if (list.length < MAX_MATCHES_PER_SESSION && !list.includes(hit.source_id)) list.push(hit.source_id)
      continue
    }
    if (grouped.size >= limit) continue
    grouped.set(sessionID, [hit.source_id])
  }
  if (grouped.size === 0) return { results: [] }

  const sessionIDs = Array.from(grouped.keys())
  const sessionMap = new Map(
    (yield* db.select().from(SessionTable).where(inArray(SessionTable.id, sessionIDs)).all().pipe(Effect.orDie)).map(
      (row) => [row.id, row] as const,
    ),
  )

  const messageIDs = Array.from(grouped.entries()).flatMap(([sessionID, sources]) =>
    sources.flatMap((source) => (source === sessionID ? [] : [SessionMessage.ID.make(source)])),
  )
  const messageRows = yield* db
    .select()
    .from(SessionMessageTable)
    .where(inArray(SessionMessageTable.id, messageIDs))
    .all()
    .pipe(Effect.orDie)
  const messageMap = new Map((yield* decodeWindowRows(db, messageRows)).map((decoded) => [decoded.row.id, decoded] as const))

  const results: SearchResult[] = []
  for (const [sessionID, sources] of grouped) {
    const session = sessionMap.get(sessionID)
    if (!session) continue
    const matches: Match[] = []
    for (const source of sources) {
      if (source === sessionID) {
        if (!session.title) continue
        matches.push({
          type: "title",
          time: formatTime(session.time_created),
          snippet: makeSnippet(session.title, input.query),
        })
        continue
      }
      const decoded = messageMap.get(SessionMessage.ID.make(source))
      if (!decoded) continue
      const text = extractIndexedText(decoded.message)
      if (!text) continue
      matches.push({
        messageID: decoded.row.id,
        type: decoded.row.type,
        time: formatTime(decoded.row.time_created),
        snippet: makeSnippet(text, input.query),
      })
    }
    if (matches.length === 0) continue
    const summary = toSummary(session)
    results.push({ ...summary, matches })
  }

  return { results }
})

/**
 * Reads up to `limit` messages around, before or after `messageID`, or from the newest (around, before) or oldest
 * (after) message without one. Before and after exc"#;
