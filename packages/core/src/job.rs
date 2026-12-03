//! Rust counterpart of the TypeScript module `romacode/packages/core/src/job.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { and, asc, eq, exists, isNull, or } from "drizzle-orm"
//   import {
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { Event } from "@romacode/schema/job"
//   import type { Info as JobInfo } from "@romacode/schema/job"
//   import { Bus } from "./bus.js"
//   import { Database } from "./database/database.js"
//   import { JobList } from "./job/list.js"
//   import { type Recovery, RecoverySchema } from "./job/recovery.js"
//   import { JobTable } from "./job/sql.js"
//   import { SessionMessage } from "./session/message.js"
//   import { SessionInboxTable, SessionTable } from "./session/sql.js"
//   import { SessionSchema } from "./session/schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const BlockingParent_SOURCE: &str = r#"Context.Reference<string | undefined>("@romacode/Job/BlockingParent", {
  defaultValue: () => undefined,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Background = String /* typeof Background.Type */; // original: type Background = typeof Background.Type
pub type Status = String /* Background["status"] */; // original: type Status = Background["status"]
pub type SubagentReportState = String /* | {
      readonly mode: "background"
      readonly notificationID: SessionMessage.ID
      readonly recovery: Extract<Recovery, { kind: "subagent" }>
      readonly startedAt: number
    }
  | { readonly mode: "none" } */; // original: type SubagentReportState = | {
      readonly mode: "background"
      readonly notificationID: SessionMessage.ID
      readonly recovery: Extract<Recovery, { kind: "subagent" }>
      readonly startedAt: number
    }
  | { readonly mode: "none" }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SubagentOutboxReport {
    pub notificationID: String /* SessionMessage.ID */,
    pub recovery: String /* Extract<Recovery, { kind: "subagent" }> */,
    pub status: String /* Exclude<Status, "running"> */,
    pub output: Option<String>,
    pub error: Option<String>,
    pub startedAt: Option<f64>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Info {
    pub id: String,
    pub type: String,
    pub title: Option<String>,
    pub status: Status,
    pub started_at: f64,
    pub completed_at: Option<f64>,
    pub output: Option<String>,
    pub error: Option<String>,
    pub metadata: Option<String /* Record<string, unknown> */>,
    pub notificationID: Option<String /* SessionMessage.ID */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StartInput {
    pub id: String,
    pub type: String,
    pub title: Option<String>,
    pub metadata: Option<String /* Record<string, unknown> */>,
    pub recovery: Option<Recovery>,
    pub notificationID: Option<String /* SessionMessage.ID */>,
    pub background: Option<bool>,
    pub run: String /* Effect.Effect<string, unknown> */,
    pub cancel: Option<String /* Effect.Effect<void> */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WaitInput {
    pub id: String,
    pub timeout: Option<f64>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WaitResult {
    pub info: Option<Info>,
    pub timedOut: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BlockInput {
    pub id: String,
    pub sessionID: String /* SessionSchema.ID */,
}
pub type BlockResult = String /* { type: "finished" */; // original: type BlockResult = { type: "finished"
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BackgroundAllInput {
    pub sessionID: String /* SessionSchema.ID */,
    pub type: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub get: String /* (id: string) => Effect.Effect<Info | undefined> */,
    pub start: String /* (input: StartInput) => Effect.Effect<Info> */,
    pub wait: String /* (input: WaitInput) => Effect.Effect<WaitResult> */,
    pub block: String /* (input: BlockInput) => Effect.Effect<BlockResult | undefined> */,
    pub background: String /* (id: string) => Effect.Effect<Info | undefined> */,
    pub backgroundAll: String /* (input: BackgroundAllInput) => Effect.Effect<Info[]> */,
    pub cancel: String /* (id: string) => Effect.Effect<Info | undefined> */,
    pub cancelSession: String /* (sessionID: SessionSchema.ID) => Effect.Effect<Info[]> */,
    pub pendingBackground: String /* Effect.Effect<readonly Background[]> */,
    pub runningBackground: String /* Effect.Effect<readonly Recovery[]> */,
    pub backgroundJobs: String /* Effect.Effect<readonly JobList.Item[]> */,
    pub completeBackground: String /* (notificationID: SessionMessage.ID, wakeParent?: SessionSchema.ID) => Effect.Effect<void> */,
    pub isCancelled: String /* (id: string) => Effect.Effect<boolean> */,
    pub currentGeneration: String /* ( */,
    pub id: String /* string, */,
    pub prepareSubagentReport: String /* (id: string, boundGeneration?: number) => Effect.Effect<SubagentReportState> */,
    pub recordSubagentReport: String /* (report: SubagentOutboxReport) => Effect.Effect<void> */,
    pub deleteBackgroundRow: String /* (notificationID: SessionMessage.ID) => Effect.Effect<void> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const make_SOURCE: &str = r#"Effect.gen(function* () {
  const db = (yield* Database.Service).db
  const state: State = {
    jobs: yield* SynchronizedRef.make(new Map()),
    generations: yield* Ref.make(0),
    scope: yield* Scope.Scope,
  }
  const bus = Option.getOrUndefined(yield* Effect.serviceOption(Bus.Service))

  // Clients follow listed jobs through this instead of polling the list.
  const updated = (listed: JobInfo | undefined) =>
    bus && listed ? bus.publish(Event.Updated, { info: listed }).pipe(Effect.asVoid) : Effect.void
  const listed = (info: Info, recovery: Recovery | undefined) => (recovery ? JobList.item(info, recovery) : undefined)

  const consume = (id: string, generation: Scope.Closeable) =>
    SynchronizedRef.update(state.jobs, (jobs) => {
      const job = jobs.get(id)
      if (!job || job.scope !== generation || job.info.status === "running" || job.consumed) return jobs
      const next = new Map(jobs)
      // Order history by first consumption, not by start time or subsequent reads.
      next.delete(id)
      next.set(id, { ...job, consumed: true })
      const completed = [...next].filter(([, job]) => job.consumed && !job.info.notificationID)
      for (const [id] of completed.slice(0, -COMPLETED_LIMIT)) next.delete(id)
      return next
    })

  // Pure SQL: `recordSubagentReport` runs it inside Bus.publish's commit callback. Every column is required so the
  // conflict update never silently skips one.
  const upsertBackground = (values: typeof JobTable.$inferSele ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"makeGlobalNode({ service: Service, layer, deps: [Database.node, Bus.node] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { Recovery }

/** A session-wide background request releases the outer blocker; its nested waits keep their own deadlines. */
const Background = Schema.Struct({
  id: Schema.String,
  notificationID: SessionMessage.ID,
  recovery: RecoverySchema,
  status: Schema.Literals(["running", "completed", "error", "cancelled"]),
  output: Schema.optionalKey(Schema.String),
  error: Schema.optionalKey(Schema.String),
})

const decodeBackground = Schema.decodeUnknownResult(Background)
const COMPLETED_LIMIT = 25

type Active = {
  info: Info
  done: Deferred.Deferred<Info>
  backgrounded: Deferred.Deferred<Info>
  scope: Scope.Closeable
  generation: number
  blockingSessions: Map<SessionSchema.ID, number>
  isBackgrounded: boolean
  settling: boolean
  consumed: boolean
  reported: boolean
  cancelledByCaller: boolean
  recovery?: Recovery
  cancel?: Effect.Effect<void>
}

type State = {
  jobs: SynchronizedRef.SynchronizedRef<Map<string, Active>>
  generations: Ref.Ref<number>
  scope: Scope.Scope
}

type FinishResult = {
  info?: Info
  done?: Deferred.Deferred<Info>
  cancel?: Effect.Effect<void>
  scope?: Scope.Closeable
  generation?: Scope.Closeable
  listed?: JobInfo
}

type BackgroundResult = {
  info?: Info
  backgrounded?: Deferred.Deferred<Info>
}

type StartResult = { info: Info } | { info: Info; job: Active }

type BlockWait = {
  done: Deferred.Deferred<Info>
  backgrounded: Deferred.Deferred<Info>
  generation: Scope.Closeable
}

type BlockStart =
  | { type: "missing" }
  | { type: "finished"; info: Info; generation: Scope.Closeable }
  | { type: "backgrounded"; info: Info }
  | { type: "wait"; wait: BlockWait }

 info: Info } | { type: "backgrounded"; info: Info }





function snapshot(job: Active): Info {
  return {
    ...job.info,
    ...(job.info.metadata ? { metadata: { ...job.info.metadata } } : {}),
  }
}

function ownerSessionID(recovery: Recovery): SessionSchema.ID {
  return recovery.kind === "subagent" ? recovery.parentSessionID : recovery.sessionID
}

function recoveryTitle(job: Active, recovery: Recovery): string | null {
  if (job.info.title !== undefined) return job.info.title
  if (recovery.kind === "shell") return recovery.command
  if (recovery.kind === "subagent") return recovery.description
  if (recovery.kind === "codemode") return "Code Mode script"
  return recovery.path
}

function matchesSession(job: Active, sessionID: SessionSchema.ID) {
  if (job.info.metadata?.sessionID === sessionID) return true
  if (job.blockingSessions.has(sessionID)) return true
  if (!job.recovery) return false
  if (job.recovery.kind === "subagent")
    return job.recovery.parentSessionID === sessionID || job.recovery.childSessionID === sessionID
  return job.recovery.sessionID === sessionID
}

function errorText(cause: Cause.Cause<unknown>) {
  const render = (error: Error): string => {
    const message = error.message || error.name || "Unknown error"
    if (!(error.cause instanceof Error)) return message
    const detail = render(error.cause)
    return detail === message || detail.startsWith(`${message}\n`) ? detail : `${message}\nCaused by: ${detail}`
  }
  return Cause.prettyErrors(cause).map(render).join("\n") || "Unknown error"
}

function incrementSession(input: Map<SessionSchema.ID, number>, sessionID: SessionSchema.ID) {
  return new Map(input).set(sessionID, (input.get(sessionID) ?? 0) + 1)
}

function decrementSession(input: Map<SessionSchema.ID, number>, sessionID: SessionSchema.ID) {
  const count = input.get(sessionID)
  if (count === undefined) return input
  const next = new Map(input)
  if (count <= 1) next.delete(sessionID)
  else next.set(sessionID, count - 1)
  return next
}

/**
 * Makes one scoped, process-local registry backed by the durable SQLite `job` table for
 * backgrounded work until its completion notification is admitted.
 */
 persisting here would resurrect it.
        // A settling generation's row belongs to the settlement commit; leaving it alone keeps
        // conflict-retained markers and late settlements consistent.
        if (status !== "cancelled" && !job.settling && !job.consumed) yield* persistBackground(next)
        return [{ info: snapshot(next), done: job.done, scope: job.scope }, new Map(jobs).set(id, next)]
      }),
    )
    if (result.info && result.done) yield* Deferred.succeed(result.done, result.info)
    if (result.done && result.info) yield* updated(listed(result.info, active.recovery))
    if (result.scope) {
      yield* Scope.close(result.scope, Exit.void).pipe(Effect.forkIn(state.scope, { startImmediately: true }))
    }
    return result.info
  })

  const get: Interface["get"] = Effect.fn("Job.get")(function* (id) {
    const job = (yield* SynchronizedRef.get(state.jobs)).get(id)
    if (!job) return undefined
    return snapshot(job)
  })

  const start: Interface["start"] = Effect.fnUntraced(function* (input) {
    return yield* Effect.uninterruptibleMask((restore) =>
      Effect.gen(function* () {
        const started_at = yield* Clock.currentTimeMillis
        const done = yield* Deferred.make<Info>()
        const backgrounded = yield* Deferred.make<Info>()
        const result = yield* SynchronizedRef.modifyEffect(
          state.jobs,
          Effect.fnUntraced(function* (jobs): Effect.fn.Return<readonly [StartResult, Map<string, Active>]> {
            const existing = jobs.get(input.id)
            // A settling generation is already reporting; new work starts a fresh generation.
            if (existing?.info.status === "running" && !existing.settling) {
              return [{ info: snapshot(existing) }, jobs]
            }
            const scope = yield* Scope.fork(state.scope, "parallel")
            // Closing the registry interrupts the work without settling it; interrupt its observers too.
            yield* Scope.addFinalizer(scope, Deferred.interrupt(done))
            const notificationID =
              input.notificationID ?? (input.background && input.recovery ? SessionMess"#;
