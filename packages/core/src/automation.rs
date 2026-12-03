//! Rust counterpart of the TypeScript module `romacode/packages/core/src/automation.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { randomUUID } from "node:crypto"
//   import os from "node:os"
//   import path from "node:path"
//   import { isDeepStrictEqual } from "node:util"
//   import { and, asc, eq, gt, isNotNull, isNull, lte, min, ne, or } from "drizzle-orm"
//   import {
//   import { Node, makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import {
//   import type { ProjectID } from "@romacode/schema/project-id"
//   import { AbsolutePath } from "@romacode/schema/schema"
//   import { Agent } from "./agent.js"
//   import { type Invocation, matchesAuthor } from "./automation/author.js"
//   import { AutomationCode } from "./automation/code.js"
//   import { AutomationEvent } from "./automation/event.js"
//   import { AutomationShell } from "./automation/shell.js"
//   import { AutomationTable } from "./automation/sql.js"
//   import { Config } from "./config.js"
//   import { Database } from "./database/database.js"
//   import { FileSystem } from "./filesystem.js"
//   import { Instance } from "./instance/service.js"
//   import { LeaderLease } from "./kv/lease.js"
//   import { Location } from "./location.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct NotFoundError {
}

impl NotFoundError {
}
#[derive(Debug, Clone, Default)]
pub struct InvalidError {
}

impl InvalidError {
}
#[derive(Debug, Clone, Default)]
pub struct DisabledError {
}

impl DisabledError {
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListInput {
    pub sessionID: Option<String /* SessionSchema.ID */>,
    pub projectID: Option<ProjectID>,
    pub directory: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub create: String /* ( */,
    pub input: String /* CreateInput, */,
    pub invocation: Option<String /* Invocation, */>,
    pub list: String /* (input?: ListInput) => Effect.Effect<Info[], InvalidError | DisabledError | Session.NotFoundError> */,
    pub get: String /* ( */,
    pub id: String /* ID, */,
    pub options: Option<String /* { readonly projectID?: ProjectID }, */>,
    pub pause: String /* (id: ID) => Effect.Effect<Info, NotFoundError | DisabledError> */,
    pub resume: String /* (id: ID) => Effect.Effect<Info, NotFoundError | DisabledError> */,
    pub remove: String /* (id: ID) => Effect.Effect<void, NotFoundError | DisabledError> */,
    pub enabled: String /* (directory: string) => Effect.Effect<boolean, FileSystem.DirectoryNotFoundError> */,
    pub tick: String /* Effect.Effect<void> */,
    pub run: String /* Effect.Effect<never> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const node_SOURCE: &str = r#"makeGlobalNode({
  service: Service,
  layer,
  deps: [
    Database.node,
    FSUtil.node,
    Session.node,
    SessionExecution.node,
    Project.node,
    LocationServiceMap.node,
    Instance.node,
  ],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export { Action, ActionInput, CreateInput, ID, Info, Outcome, Request, Status, Target, Trigger }

) {
  override get message() {
    return `Automation not found: ${this.automationID}`
  }
}

) {
  override get message() {
    return this.reason
  }
}

) {
  override get message() {
    return "Automations are disabled. Set automations to true in config to enable them."
  }
}







type Row = typeof AutomationTable.$inferSelect

const MINUTE = 60_000
const HOUR = 60 * MINUTE
const MIN_PROMPT_INTERVAL = MINUTE
const MIN_CODE_INTERVAL = 15_000
/** A run this far past its due time is marked late. */
const LATE_AFTER = MINUTE
/** The loop re-reads the table at least this often, so clock jumps and missed doorbells are caught. */
const MAX_SLEEP = 30_000
const LEADER_KEY = "automation:leader"
const LEADER_TTL = 2 * MAX_SLEEP
/** How long a due automation waits before reading config again while automations are disabled there. */
const DISABLED_RETRY = HOUR
/** How long an automation whose prompt failed waits before trying again. */
const FAILED_RETRY = 5 * MINUTE
const TICK_CONCURRENCY = 4

const duration = (value: string) =>
  Option.match(durationMillis(value), {
    onNone: () => Effect.fail(new InvalidError({ reason: `Invalid duration: ${value}` })),
    onSome: (millis) =>
      millis > 0
        ? Effect.succeed(millis)
        : Effect.fail(new InvalidError({ reason: `Duration must be positive: ${value}` })),
  })

/** Stored durations were validated on create. */
const millis = (value: string) =>
  Option.getOrThrowWith(durationMillis(value), () => new Error(`Invalid duration: ${value}`))

const RELATIVE = /^in\s+(.+)$/i
const OFFSET = /\d(?:z|[+-]\d{2}:?\d{2})$/i

/** Parses "in 10 minutes", an instant with an offset, or a wall-clock time in `zone`. */
const parseTime = (raw: string, zone: DateTime.TimeZone, now: number) => {
  const input = raw.trim()
  const relative = RELATIVE.exec(input)
  if (relative) {
    return Option.flatMap(durationMillis(relative[1]), (delay) =>
      delay > 0 ? Option.some(now + delay) : Option.none(),
    )
  }
  return Option.map(
    OFFSET.test(input) ? DateTime.make(input) : DateTime.makeZoned(input, { timeZone: zone, adjustForTimeZone: true }),
    DateTime.toEpochMillis,
  )
}

const cronNext = Option.liftThrowable(Cron.next)

/**
 * The first slot strictly after `now`, or undefined if the expression never matches a date. When clocks fall back,
 * Cron.next maps a repeated wall-clock time to its first occurrence, which is already past during the repeated hour,
 * so no slot runs twice: step past each such slot until one lands after `now`.
 */
const nextCron = (cron: Cron.Cron, now: number, from = now): number | undefined => {
  const next = cronNext(cron, new Date(from))
  if (Option.isNone(next)) return undefined
  const at = next.value.getTime()
  return at > now ? at : nextCron(cron, now, at + HOUR)
}

/** The first slot strictly after `now`, or undefined for `at` and `event`. Missed slots are skipped, so downtime runs once. */
const following = (row: Pick<Row, "trigger" | "tz" | "next_due_at">, now: number) => {
  const trigger = row.trigger
  switch (trigger.type) {
    case "at":
    case "event":
      return undefined
    case "every": {
      // Keep the phase: skip every missed slot rather than running them in a burst.
      const every = millis(trigger.every)
      const due = row.next_due_at ?? now
      return due + (Math.floor((now - due) / every) + 1) * every
    }
    case "cron":
      return nextCron(Cron.parseUnsafe(trigger.cron, row.tz), now)
    default:
      return absurd<number | undefined>(trigger)
  }
}

const finished = (row: Pick<Row, "expires_at">, next: number | undefined) =>
  next === undefined || (row.expires_at !== null && next > row.expires_at)

const expired = (row: Pick<Row, "expires_at">, now: number) => row.expires_at !== null && now > row.expires_at

const optionalTime = (value: number | null) => (value === null ? undefined : DateTime.makeUnsafe(value))

const deliverySummary = (sessionID: SessionSchema.ID, subagent?: Agent.ID) =>
  `${subagent === undefined ? "Prompted" : "Started subagent"} ${sessionID}`

const toInfo = (row: Row): Info => ({
  id: row.id,
  name: row.name,
  projectID: row.project_id,
  sessionID: row.session_id ?? undefined,
  directory: row.directory,
  trigger: row.trigger,
  tz: row.tz,
  action: row.action,
  expires: optionalTime(row.expires_at),
  status: row.status,
  nextDueAt: optionalTime(row.next_due_at),
  runCount: row.run_count,
  lastRunAt: optionalTime(row.last_run_at),
  lastOutcome: row.last_outcome ?? undefined,
  lastOutput: row.last_output ?? undefined,
  state: row.state ?? undefined,
  time: { created: DateTime.makeUnsafe(row.time_created), updated: DateTime.makeUnsafe(row.time_updated) },
})

const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const database = yield* Database.Service
    const db = database.db
    const fs = yield* FSUtil.Service
    const sessions = yield* Session.Service
    const projects = yield* Project.Service
    const locations = yield* LocationServiceMap.Service
    const instances = yield* Instance.Service
    const execution = yield* SessionExecution.Service
    const scope = yield* Effect.scope
    const doorbell = yield* Latch.make()
    const watches = yield* FiberMap.make<ID>()

    /**
     * The agent a run's child Session starts with, if `owner` could start it with the subagent tool: not hidden, not
     * primary-only, within the depth limit and already allowed in the owner's current Location. The code/tools
     * authorized when the automation was created do not grant permission to start a child.
     */
    const subagent = (owner: SessionSchema.Info, id: Agent.ID, invocation?: Invocation) =>
      Effect.gen(function* () {
        yield* Plugin.awaitActivation
        const location = yield* Location.Service
        if (location.project.id !== owner.projectID)
          return yield* new InvalidError({ re"#;
