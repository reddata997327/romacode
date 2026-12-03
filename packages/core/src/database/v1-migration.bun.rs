//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/v1-migration.bun.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Cause, Effect, Fiber, Layer, Option, Schema, Semaphore } from "effect"
//   import { Database } from "./database.js"
//   import { storedAbsolutePath } from "./path.js"
//   import { SessionMessageTable, SessionTable } from "../session/sql.js"
//   import { SessionV1 } from "@romacode/schema/session-v1"
//   import { SessionMessage } from "../session/message.js"
//   import { SessionSchema } from "../session/schema.js"
//   import { KVTable } from "../kv/sql.js"
//   import { EventSequenceTable } from "../event/sql.js"
//   import { eq, sql } from "drizzle-orm"
//   import { Global } from "@romacode/util/global"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { existsSync } from "node:fs"
//   import path from "node:path"
//   import type { Database as SQLiteDatabase } from "bun:sqlite"
//   import { Agent } from "@romacode/schema/agent"
//   import { Project } from "../project.js"
//   import { AbsolutePath } from "../schema.js"
//   import { ProjectTable } from "../project/sql.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SourceMessage {
    pub id: String,
    pub session_id: String,
    pub time_created: f64,
    pub time_updated: f64,
    pub data: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SourcePart {
    pub id: String,
    pub message_id: String,
    pub session_id: String,
    pub time_created: f64,
    pub time_updated: f64,
    pub data: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TransformInput {
    pub session: String /* typeof SessionTable.$inferSelect */,
    pub messages: String /* ReadonlyArray<SourceMessage> */,
    pub parts: String /* ReadonlyArray<SourcePart> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Warning {
    pub reason: String,
    pub sessionID: String,
    pub messageID: Option<String>,
    pub partID: Option<String>,
    pub observedType: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TransformResult {
    pub messages: String /* ReadonlyArray<{ */,
    pub id: String,
    pub session_id: String,
    pub type: String /* SessionMessage.Type */,
    pub seq: f64,
    pub time_created: f64,
    pub time_updated: f64,
    pub data: String /* Record<string, unknown> */,
    pub session: String /* Pick< */,
    pub watermark: f64,
    pub warnings: String /* ReadonlyArray<Warning> */,
}
pub type Status = String /* | { readonly status: "required" | "completed" }
  | { readonly status: "running" */; // original: type Status = | { readonly status: "required" | "completed" }
  | { readonly status: "running"
// Original TypeScript signature (returns TransformResult).
pub fn transformSession(_input: TransformInput) {
    // const warnings: Warning[] = []
    //   const messages = input.messages
    //     .map((row) => {
    //       const value = Option.getOrUndefined(decodeJson(row.data))
    //       const decoded =
    //         value && typeof value === "object"
    //           ? Option.getOrUndefined(decodeMessage({ ...value, id: row.id, sessionID: row.session_id }))
    //           : undefined
    //       if (decoded) return { row, value: decoded }
    //       warnings.push({ reason: "invalid-message", sessionID: input.session.id, messageID: row.id })
    //       return undefined
    //     })
    //     .filter((item): item is NonNullable<typeof item> => item !== undefined)
    //     .sort((a, b) => a.row.time_created - b.row.time_created || a.row.id.localeCompare(b.row.id))
    //   const messageIDs = new Set(input.messages.map((row) => row.id))
    //   const parts = input.parts
    //     .map((row) => {
    //       const value = Option.getOrUndefined(decodeJson(row.data))
    //       const observedType = value && typeof value === "object" && "type" in value ? String(value.type) : undefined
    //       if (!messageIDs.has(row.message_id)) {
    //         warnings.push({
    //           reason: "orphan-part",
    //           sessionID: input.session.id,
    //           messageID: row.message_id,
    //           partID: row.id,
    //           observedType,
    //         })
    //         return undefined
    //       }
    //       const decoded =
    //         value && typeof value === "object"
    //           ? Option.getOrUndefined(
    //               decodePart({ ...value, id: row.id, messageID: row.message_id, sessionID: row.session_id }),
    //             )
    //           : undefined
    //       if (decoded) return { row, value: decoded }
    //       warnings.push({
    //         reason: "invalid-part",
    //         sessionID: input.session.id,
    //         messageID: row.message_id,
    //         partID: row.id,
    //         observedType,
    //       })
    //       return undefined
    //     })
    //     .filter((item): item is NonNullable<typeof item> => item !== undefined)
    //     .sort((a, b) => a.row.id.localeCompare(b.row.id))
    //   const byMessage = Map.groupBy(parts, (item) => item.row.message_id)
    //   const paired = new Set<string>()
    //   const used = new Set(messages.map((item) => item.row.id))
    //   const projected = messages
    //     .flatMap((item) => {
    //       if (paired.has(item.row.id)) return []
    //       const owned = byMessage.get(item.row.id)?.map((part) => part.value) ?? []
    //       if (item.value.role === "user") {
    //         const compaction = owned.find((part): part is SessionV1.CompactionPart => part.type === "compaction")
    //         if (compaction) {
    //           const pairedSummary = messages.find(
    //             (candidate): candidate is (typeof messages)[number] & { value: SessionV1.Assistant } =>
    //               candidate.value.role === "assistant" &&
    // // ... (truncated 210 lines)
}
// Original TypeScript signature (returns Effect.Effect<Status, never, Database.Service>).
pub fn status() {
    // return Effect.gen(function* () {
    //     const db = (yield* Database.Service).db
    //     if (!(yield* hasLegacySessions(db))) return { status: "completed" as const }
    //     const state = yield* readState(db)
    //     if (runtimeState.status === "running") return runtimeState
    //     if (runtimeState.status === "error") return runtimeState
    //     if (state?.phase === "completed") return { status: "completed" as const }
    //     return { status: "required" as const }
    //   })
}
pub const layer_SOURCE: &str = r#"Layer.effectDiscard(
  Effect.gen(function* () {
    runtimeState = { status: "running", progress: { label: "Clearing old events" } }
    yield* run().pipe(
      Effect.matchCauseEffect({
        onFailure: (cause) =>
          Effect.sync(() => {
            runtimeState = { status: "error", error: errorText(Cause.squash(cause)) }
          }).pipe(Effect.andThen(Effect.logError("V1 migration failed", { cause }))),
        onSuccess: () =>
          Effect.sync(() => {
            runtimeState = { status: "idle" }
          }),
      }),
      Effect.forkScoped({ startImmediately: true }),
    )
  }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns Effect.Effect<RunResult, never, Database.Service | Global.Service | Project.Service | FSUtil.Service>).
pub fn run(_options: String /* Options = {} */) {
    // return lock.withPermit(
    //     Effect.gen(function* () {
    //       const db = (yield* Database.Service).db
    //       const global = yield* Global.Service
    //       const state = yield* readState(db)
    //       if (state?.phase === "completed") return { status: "completed" as const }
    //       if (!(yield* hasLegacySessions(db))) return { status: "completed" as const }
    //       const now = Date.now()
    //       yield* db.run(sql`
    //           INSERT OR IGNORE INTO project (id, worktree, time_created, time_updated, time_active, sandboxes)
    //           VALUES (${Project.ID.global}, ${path.parse(global.data).root}, ${now}, ${now}, ${now}, '[]')
    //         `)
    //       if (state === undefined)
    //         yield* db
    //           .transaction((tx) =>
    //             Effect.gen(function* () {
    //               while (true) {
    //                 yield* tx.run(sql`
    //                     DELETE FROM event
    //                     WHERE rowid IN (SELECT rowid FROM event LIMIT ${EVENT_DELETE_BATCH_SIZE})
    //                   `)
    //                 const deleted = (yield* tx.get<{ value: number }>(sql`SELECT changes() AS value`))?.value ?? 0
    //                 if (deleted < EVENT_DELETE_BATCH_SIZE) break
    //                 yield* Effect.yieldNow
    //               }
    //               yield* tx
    //                 .insert(KVTable)
    //                 .values({ key: MIGRATION_STATE_KEY, value: { phase: "sessions" } })
    //                 .run()
    //             }),
    //           )
    //           .pipe(Effect.orDie)
    //       const sourceTotal = yield* countNextSessions(nextPath(options, global.data))
    //       const legacyTotal = (yield* db.get<{ value: number }>(sql`SELECT COUNT(*) AS value FROM session`))?.value ?? 0
    //       const cursor = state?.phase === "sessions" ? state.cursor : undefined
    //       const migrated =
    //         cursor !== undefined
    //           ? ((yield* db.get<{ value: number }>(sql`SELECT COUNT(*) AS value FROM session WHERE id >= ${cursor}`))
    //               ?.value ?? 0)
    //           : 0
    //       const denominator = sourceTotal + legacyTotal
    //       updateProgress({ label: "Migrating sessions", numerator: migrated, denominator })
    //       yield* importNextDatabase(db, nextPath(options, global.data), (completed) => {
    //         updateProgress({ label: "Migrating sessions", numerator: migrated + completed, denominator })
    //       })
    //       updateProgress({ label: "Migrating sessions", numerator: migrated + sourceTotal, denominator })
    //       const projects = new Map(
    //         (yield* db.all<{ id: string; worktree: string }>(sql`SELECT id, worktree FROM project`)).map((project) => [
    //           project.id,
    //           project.worktree,
    //         ]),
    //       )
    //       const directories = new Map<string, { project: Project.Resolved; path: string } | undefined>()
    //       let lookupTimedOut = false
    //       while (true) {
    //         const state = yield* readState(db)
    //         const cursorValue = state?.phase === "sessions" ? state.cursor : undefined
    //         const nextID = yield* db.get<{
    //           id: string
    //           project_id: string
    // // ... (truncated 160 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Progress = {
  readonly label: string
  readonly numerator?: number
  readonly denominator?: number
}

 readonly progress: Progress }
  | { readonly status: "error"; readonly error: string }

type RunResult = {
  readonly status: "completed"
}

type Options = {
  readonly nextDatabasePath?: string
}

type MigrationState = { readonly phase: "sessions"; readonly cursor?: string } | { readonly phase: "completed" }

type RuntimeState =
  | { readonly status: "idle" }
  | { readonly status: "running"; readonly progress: Progress }
  | { readonly status: "error"; readonly error: string }

type NextProject = {
  readonly id: string
  readonly worktree: string
  readonly vcs: string | null
  readonly name: string | null
  readonly icon_url: string | null
  readonly icon_url_override: string | null
  readonly icon_color: string | null
  readonly time_created: number
  readonly time_updated: number
  readonly time_initialized: number | null
  readonly sandboxes: string
  readonly commands: string | null
}

type NextColumns<A> = Record<keyof A, "required" | "nullable" | { readonly fallback: keyof A & string }>

const NEXT_PROJECT_COLUMNS = {
  id: "required",
  worktree: "required",
  vcs: "nullable",
  name: "nullable",
  icon_url: "nullable",
  icon_url_override: { fallback: "icon_url" },
  icon_color: "nullable",
  time_created: "required",
  time_updated: "required",
  time_initialized: "nullable",
  sandboxes: "required",
  commands: "nullable",
} satisfies NextColumns<NextProject>

type NextSession = {
  readonly id: string
  readonly project_id: string
  readonly workspace_id: string | null
  readonly parent_id: string | null
  readonly fork_session_id: string | null
  readonly fork_boundary: string | null
  readonly slug: string
  readonly directory: string
  readonly path: string | null
  readonly title: string | null
  readonly version: string
  readonly share_url: string | null
  readonly summary_additions: number | null
  readonly summary_deletions: number | null
  readonly summary_files: number | null
  readonly summary_diffs: string | null
  readonly metadata: string | null
  readonly cost: number
  readonly tokens_input: number
  readonly tokens_output: number
  readonly tokens_reasoning: number
  readonly tokens_cache_read: number
  readonly tokens_cache_write: number
  readonly revert: string | null
  readonly permission: string | null
  readonly agent: string | null
  readonly model: string | null
  readonly time_created: number
  readonly time_updated: number
  readonly time_compacting: number | null
  readonly time_archived: number | null
  readonly time_suspended: number | null
}

const NEXT_SESSION_COLUMNS = {
  id: "required",
  project_id: "required",
  workspace_id: "nullable",
  parent_id: "nullable",
  fork_session_id: "nullable",
  fork_boundary: "nullable",
  slug: "required",
  directory: "required",
  path: "nullable",
  title: "nullable",
  version: "required",
  share_url: "nullable",
  summary_additions: "nullable",
  summary_deletions: "nullable",
  summary_files: "nullable",
  summary_diffs: "nullable",
  metadata: "nullable",
  cost: "required",
  tokens_input: "required",
  tokens_output: "required",
  tokens_reasoning: "required",
  tokens_cache_read: "required",
  tokens_cache_write: "required",
  revert: "nullable",
  permission: "nullable",
  agent: "nullable",
  model: "nullable",
  time_created: "required",
  time_updated: "required",
  time_compacting: "nullable",
  time_archived: "nullable",
  time_suspended: "nullable",
} satisfies NextColumns<NextSession>

type NextMessage = {
  readonly id: string
  readonly session_id: string
  readonly type: string
  readonly seq: number
  readonly time_created: number
  readonly time_updated: number
  readonly data: string
}

const lock = Semaphore.makeUnsafe(1)
const MIGRATION_STATE_KEY = "migration.v1-v2"
const EVENT_DELETE_BATCH_SIZE = 1_000
const decodeJson = Schema.decodeUnknownOption(Schema.fromJsonString(Schema.Unknown))
const decodeMessage = Schema.decodeUnknownOption(SessionV1.Info)
const decodePart = Schema.decodeUnknownOption(SessionV1.Part)
let runtimeState: RuntimeState = { status: "idle" }





function errorText(input: unknown): string {
  if (!(input instanceof Error)) return String(input)
  const cause = input.cause
  return cause === undefined ? input.message : `${input.message}\nCaused by: ${errorText(cause)}`
}

function updateProgress(progress: Progress) {
  if (runtimeState.status === "running") runtimeState = { status: "running", progress }
}



// V1 grouped non-git sessions under global; V2 resolves an owner for each directory.
// Discovery must not publish adoption events for sessions already stored in V2.
// Any failure keeps the session under global. The lookup runs detached so a filesystem or git call
// that ignores interruption cannot stall the migration; Option.none means it timed out.
function resolveDirectory(directory: string) {
  return Effect.gen(function* () {
    const fiber = yield* Effect.forkDetach(
      Effect.gen(function* () {
        if (!directory) return
        const fs = yield* FSUtil.Service
        const normalized = yield* fs
          .realPath(path.resolve(FSUtil.windowsPath(directory)))
          .pipe(Effect.orElseSucceed(() => undefined))
        if (!normalized || !(yield* fs.isDir(normalized))) return
        const projects = yield* Project.Service
        const project = yield* projects.resolve(AbsolutePath.make(normalized), { persist: false })
        return {
          project,
          path: path.relative(project.directory, normalized).replaceAll("\\", "/"),
        }
      }),
    )
    const result = yield* Fiber.join(fiber).pipe(
      Effect.catchDefect((defect) =>
        Effect.logWarning("Failed to resolve V1 session directory", { directory, defect }).pipe(Effect.as(undefined)),
      ),
      Effect.timeoutOption("5 seconds"),
    )
    if (Option.isNone(result)) yield* Effect.forkDetach(Fiber.interrupt(fiber))
    return result
  })
}
"#;
