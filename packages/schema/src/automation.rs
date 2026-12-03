//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/automation.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Duration, Option, Schema } from "effect"
//   import { Agent } from "./agent.js"
//   import { ascending } from "./identifier.js"
//   import { ProjectID } from "./project-id.js"
//   import { DateTimeUtcFromMillis, NonNegativeInt, optional, statics } from "./schema.js"
//   import { SessionID } from "./session-id.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ID_SOURCE: &str = r#"Schema.String.check(Schema.isStartingWith("aut_")).pipe(
  Schema.brand("Automation.ID"),
  Schema.annotate({ identifier: "Automation.ID" }),
  statics((schema) => ({
    create: () => schema.make("aut_" + ascending()),
  })),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ID = String /* typeof ID.Type */; // original: type ID = typeof ID.Type
pub const durationMillis_SOURCE: &str = r#"(value: string) => decodeDuration(value).pipe(Option.map(Duration.toMillis))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const DurationString_SOURCE: &str = r#"Schema.String.annotate({
  identifier: "Automation.Duration",
  description: 'A duration such as "90 seconds", "5 minutes" or "2 hours".',
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const At_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("at"),
  at: Schema.String.annotate({
    description: 'An instant with an offset, a wall-clock time in tz such as "2026-10-27T09:00", or "in 10 minutes".',
  }),
  ...zone,
}).annotate({ identifier: "Automation.Trigger.At" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type At = String; // original interface had only unsupported members
pub const Every_SOURCE: &str = r#"Schema.Struct({ type: Schema.tag("every"), every: DurationString, ...zone }).annotate({
  identifier: "Automation.Trigger.Every",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Every = String; // original interface had only unsupported members
pub const Cron_SOURCE: &str = r#"Schema.Struct({ type: Schema.tag("cron"), cron: Schema.String, ...zone }).annotate({
  identifier: "Automation.Trigger.Cron",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Cron = String; // original interface had only unsupported members
pub const Event_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("event"),
  server: Schema.NonEmptyString,
  event: Schema.NonEmptyString,
  args: Schema.Record(Schema.String, Schema.Json).pipe(optional),
}).annotate({ identifier: "Automation.Trigger.Event" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Event = String; // original interface had only unsupported members
pub const Trigger_SOURCE: &str = r#"Schema.Union([At, Every, Cron, Event]).pipe(
  Schema.toTaggedUnion("type"),
  Schema.annotate({ identifier: "Automation.Trigger" }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Trigger = String /* typeof Trigger.Type */; // original: type Trigger = typeof Trigger.Type
pub const Target_SOURCE: &str = r#"Schema.Union([
  Schema.Struct({ session: SessionID, subagent: absent }),
  Schema.Struct({ subagent: Agent.ID, session: absent }),
]).annotate({ identifier: "Automation.Target" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Target = String /* typeof Target.Type */; // original: type Target = typeof Target.Type
pub const runSessionID_SOURCE: &str = r#"(id: ID, run: number) => SessionID.make(`ses_${id}_${run}`)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const isRunSession_SOURCE: &str = r#"(sessionID: SessionID) => sessionID.startsWith("ses_aut_")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const PromptAction_SOURCE: &str = r#"Schema.Struct({ type: Schema.tag("prompt"), prompt: Schema.String, to: Target }).annotate({
  identifier: "Automation.Action.Prompt",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type PromptAction = String; // original interface had only unsupported members
pub const CodeResult_SOURCE: &str = r#"Schema.Struct({
  state: Schema.Json.pipe(optional),
  done: Schema.Boolean.pipe(optional),
  send: Schema.Struct({
    prompt: Schema.String.check(Schema.isPattern(/\S/)),
    to: Schema.Struct({ subagent: Agent.ID.check(Schema.isPattern(/\S/)) }).pipe(optional),
  }).pipe(optional),
}).annotate({ identifier: "Automation.CodeResult" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CodeResult = String; // original interface had only unsupported members
pub const decodeCodeResult_SOURCE: &str = r#"Schema.decodeUnknownResult(Schema.NullOr(CodeResult), { onExcessProperty: "error" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const CodeAction_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("code"),
  code: Schema.String,
  args: Schema.Json.pipe(optional),
}).annotate({ identifier: "Automation.Action.Code" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CodeAction = String; // original interface had only unsupported members
pub const ShellAction_SOURCE: &str = r#"Schema.Struct(shellFields).annotate({ identifier: "Automation.Action.Shell" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ShellAction = String; // original interface had only unsupported members
pub const Action_SOURCE: &str = r#"Schema.Union([PromptAction, CodeAction, ShellAction]).pipe(
  Schema.toTaggedUnion("type"),
  Schema.annotate({ identifier: "Automation.Action" }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Action = String /* typeof Action.Type */; // original: type Action = typeof Action.Type
pub const Status_SOURCE: &str = r#"Schema.Literals(["active", "paused", "done"]).annotate({ identifier: "Automation.Status" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Status = String /* typeof Status.Type */; // original: type Status = typeof Status.Type
pub const Outcome_SOURCE: &str = r#"Schema.Literals(["fired", "late", "skipped", "disabled", "failed", "expired"]).annotate({
  identifier: "Automation.Outcome",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Outcome = String /* typeof Outcome.Type */; // original: type Outcome = typeof Outcome.Type
pub const Info_SOURCE: &str = r#"Schema.Struct({
  id: ID,
  name: Schema.String,
  projectID: ProjectID,
  /** The Session that created it, if any. Deleting that Session does not delete the automation. */
  sessionID: SessionID.pipe(optional),
  directory: Schema.String,
  trigger: Trigger,
  tz: Schema.String,
  action: Action,
  expires: DateTimeUtcFromMillis.pipe(optional),
  status: Status,
  nextDueAt: DateTimeUtcFromMillis.pipe(optional),
  runCount: NonNegativeInt,
  lastRunAt: DateTimeUtcFromMillis.pipe(optional),
  lastOutcome: Outcome.pipe(optional),
  lastOutput: Schema.String.pipe(optional),
  state: Schema.Json.pipe(optional),
  time: Schema.Struct({ created: DateTimeUtcFromMillis, updated: DateTimeUtcFromMillis }),
}).annotate({ identifier: "Automation.Info" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Info = String; // original interface had only unsupported members
pub const PromptActionInput_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("prompt"),
  prompt: Schema.String.check(Schema.isMinLength(1)).annotate({
    description: "The message the target Session receives, with enough context to act on it without this conversation.",
  }),
  to: Target.pipe(optional).annotate({
    description:
      'Where the prompt goes: { session: "ses_..." }, or { subagent: "<agent>" } to start a new child of the creating Session with that agent each run. Defaults to the creating Session.',
  }),
}).annotate({ identifier: "Automation.PromptActionInput" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type PromptActionInput = String; // original interface had only unsupported members
pub const CodeActionInput_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("code"),
  code: Schema.String.check(Schema.isMinLength(1)).annotate({
    description: [
      "Code Mode JavaScript run on each trigger with no model (32 KB output cap).",
      'Call tools statically as tools.<ns>.<tool>(...) or tools["ns-name"].tool(...)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CodeActionInput = String; // original interface had only unsupported members
pub const ShellActionInput_SOURCE: &str = r#"Schema.Struct({
  ...shellFields,
  command: shellFields.command.annotate({
    description: "The fixed shell command to run on each trigger without a model.",
  }),
}).annotate({ identifier: "Automation.ShellActionInput" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ShellActionInput = String; // original interface had only unsupported members
pub const ActionInput_SOURCE: &str = r#"Schema.Union([PromptActionInput, CodeActionInput, ShellActionInput]).pipe(
  Schema.toTaggedUnion("type"),
  Schema.annotate({ identifier: "Automation.ActionInput" }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ActionInput = String /* typeof ActionInput.Type */; // original: type ActionInput = typeof ActionInput.Type
pub const Request_SOURCE: &str = r#"Schema.Struct({
  name: Schema.String.check(Schema.isMinLength(1)).annotate({ description: "A short label shown in lists." }),
  trigger: Trigger.annotate({
    description:
      'When it runs: { type: "at", at: "in 20 minutes" | "2026-10-27T09:00" }, { type: "every", every: "1 hour" } or { type: "cron", cron: "0 9 * * 1-5" }, each with an optional tz. Or { type: "event", server, event, args? } for a connected MCP server advertising push delivery.',
  }),
  action: ActionInput.annotate({
    description:
      'What it does: { type: "prompt", prompt, to? } sends a prompt"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Request = String; // original interface had only unsupported members
pub const CreateInput_SOURCE: &str = r#"Schema.Struct({
  // A creating Session supplies the directory, default recipient, and authority for code or child actions.
  sessionID: SessionID.pipe(optional),
  directory: Schema.String.annotate({
    description: "Where it runs when there is no Session. Defaults to the server user's home folder.",
  }).pipe(optional),
  ...Request.fields,
}).annotate({ identifier: "Automation.CreateInput" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CreateInput = String; // original interface had only unsupported members

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const decodeDuration = Schema.decodeUnknownOption(Schema.DurationFromString)

/** Milliseconds in a duration string, or `None` when it is not one. */
/** A duration such as "90 seconds", "5 minutes" or "2 hours". The service validates it, since clients cannot run a custom check. */
const zone = {
  tz: Schema.String.pipe(optional).annotate({
    description: "IANA time zone. Defaults to the configured timezone, then the server's local zone.",
  }),
}

/** Runs once: at an instant with an offset, a wall-clock time in `tz` such as "2026-10-27T09:00", or "in 10 minutes". */






/** Declares a variant field absent, so `{ session, subagent }` fails instead of silently dropping one. */
const absent = Schema.optionalKey(Schema.Never)

/** Where a prompt action goes: an existing Session, or a new child of the creating Session with an agent on every run. */
/** The child Session a `{ subagent }` run starts, derived from the run so a retry adopts it instead of starting another. */
/** Whether a Session is a `{ subagent }` run's child, which finishes without reporting to or waking its parent. */


/** Code can hand off one prompt, but cannot choose a Session by id. Reject unknown keys rather than dropping a target. */

// Code Mode represents a program that returns nothing as JSON null.
/**
 * Runs `code` in a confined Code Mode runtime with no model call and no `fetch`. Tools called statically as
 * `tools.<path>(...)` are extracted from the AST and authorized at creation. The program receives
 * `input = { state, now, runs, args, event? }` and returns nothing or a `CodeResult`.
 */


const shellFields = { type: Schema.tag("shell"), command: Schema.NonEmptyString }







 each is authorized once at creation to run unattended.',
      "A shell command still running at its timeout is stopped and the call throws; it never moves to the background.",
      "Receives input = { state, now, runs, args } (also globals): state starts null, now is epoch ms, runs counts earlier runs.",
      "Event triggers also receive input.event = { id, timestamp, data }; data follows the event type's payloadSchema.",
      "Return nothing, or { state?, done?, send? }. JSON state is kept for the next run; done: true stops. lastOutput shows the delivery target and any logs.",
      "Return at most one send per run. { send: { prompt } } steers the creating session; { send: { prompt, to: { subagent } } } starts a permitted child that does not report back. No session IDs. Omit send to stay quiet. A rejected send commits neither state nor done.",
      'Example code string: if (runs < 2) return; return { done: true, send: { prompt: "Three checks elapsed. Review the build." } }',
    ].join(" "),
  }),
  args: Schema.Json.pipe(optional).annotate({ description: "JSON passed to every run as input.args." }),
}).annotate({ identifier: "Automation.CodeActionInput" })




/** An automation as callers describe it: a name, when it runs, what it does, and when it stops. */
 { type: "code", code, args? } runs Code Mode; { type: "shell", command } runs a fixed shell command.',
  }),
  expires: Schema.String.pipe(optional).annotate({
    description: 'When it stops for good: an instant, a wall-clock time in tz, or "in 8 hours".',
  }),
}).annotate({ identifier: "Automation.Request" })"#;
