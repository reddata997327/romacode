//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/machine.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { optional } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Version_SOURCE: &str = r#"Schema.String.check(
  Schema.isPattern(/^(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)$/),
).annotate({ identifier: "Machine.Version" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Version = String /* typeof Version.Type */; // original: type Version = typeof Version.Type
pub const UpdateMode_SOURCE: &str = r#"Schema.Literals(["drain", "force"]).annotate({ identifier: "Machine.UpdateMode" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type UpdateMode = String /* typeof UpdateMode.Type */; // original: type UpdateMode = typeof UpdateMode.Type
pub const UpdateState_SOURCE: &str = r#"Schema.Literals(["downloading", "draining", "restarting", "up-to-date"]).annotate({
  identifier: "Machine.UpdateState",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type UpdateState = String /* typeof UpdateState.Type */; // original: type UpdateState = typeof UpdateState.Type
pub const Refusal_SOURCE: &str = r#"Schema.Union([
  /** The worker speaks a different protocol version than this server. Update whichever is older. */
  Schema.Struct({ type: Schema.Literal("protocol-mismatch"), worker: Schema.Int, server: Schema.Int }),
  /** The worker's first message could not be read. */
  Schema.Struct({ type: Schema.Literal("protocol-error") }),
]).annotate({ identifier: "Machine.Refusal" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Refusal = String /* typeof Refusal.Type */; // original: type Refusal = typeof Refusal.Type
pub const Transport_SOURCE: &str = r#"Schema.Union([
  Schema.Struct({ type: Schema.Literal("websocket") }),
  Schema.Struct({
    type: Schema.Literal("iroh"),
    /** The path Iroh selected, once it has one. */
    route: Schema.optionalKey(
      Schema.Struct({
        path: Schema.Literals(["direct", "relayed"]),
        rtt: Schema.Number.annotate({ description: "Round-trip time in milliseconds" }),
      }),
    ),
  }),
]).annotate({ identifier: "Machine.Transport" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Transport = String /* typeof Transport.Type */; // original: type Transport = typeof Transport.Type
pub const Status_SOURCE: &str = r#"Schema.Union([
  /** Added, and no worker has joined it yet. */
  Schema.Struct({ type: Schema.Literal("unpaired") }),
  /** Joined, and no worker is connected. */
  Schema.Struct({ type: Schema.Literal("offline") }),
  Schema.Struct({
    type: Schema.Literal("online"),
    os: Schema.String,
    arch: Schema.String,
    /** The worker's version, when it reports one. */
    version: Schema.optionalKey(Schema.String),
    connection: Schema.optionalKey(Transport),
  }),
  /** The worker's last connection was refused, and none has been served since. */
  Schema.Struct({ type: Schema.Literal("incompatible"), reason: Refusal }),
]).annotate({ identifier: "Machine.Status" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Status = String /* typeof Status.Type */; // original: type Status = typeof Status.Type
pub const Info_SOURCE: &str = r#"Schema.Struct({
  id: Schema.String,
  status: Status,
}).annotate({ identifier: "Machine.Info" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Info = String /* typeof Info.Type */; // original: type Info = typeof Info.Type
pub const Reach_SOURCE: &str = r#"Schema.Struct({
  type: Schema.Literal("url"),
  url: Schema.String,
}).annotate({ identifier: "Machine.Reach" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Reach = String /* typeof Reach.Type */; // original: type Reach = typeof Reach.Type
pub const InviteReach_SOURCE: &str = r#"Schema.Union([Reach, Schema.Struct({ type: Schema.Literal("iroh") })])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type InviteReach = String /* typeof InviteReach.Type */; // original: type InviteReach = typeof InviteReach.Type
pub const AddPayload_SOURCE: &str = r#"Schema.Struct({
  name: Schema.String,
  reach: Schema.Array(Reach),
  replace: Schema.optional(Schema.Boolean),
}).annotate({ identifier: "Machine.AddPayload" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type AddPayload = String /* typeof AddPayload.Type */; // original: type AddPayload = typeof AddPayload.Type
pub const UpdatePayload_SOURCE: &str = r#"Schema.Struct({
  /** The worker version to run, `major.minor.patch`. The version this server recommends when absent. */
  version: optional(Schema.String),
  /** `drain` when absent. */
  mode: optional(UpdateMode),
}).annotate({ identifier: "Machine.UpdatePayload" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type UpdatePayload = String /* typeof UpdatePayload.Type */; // original: type UpdatePayload = typeof UpdatePayload.Type
pub const UpdateResult_SOURCE: &str = r#"Schema.Struct({
  machine: Schema.String,
  version: Version,
  state: UpdateState,
  runningProcesses: Schema.optionalKey(Schema.Int),
  activeForwards: Schema.optionalKey(Schema.Int),
}).annotate({ identifier: "Machine.UpdateResult" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type UpdateResult = String /* typeof UpdateResult.Type */; // original: type UpdateResult = typeof UpdateResult.Type
pub const Invite_SOURCE: &str = r#"Schema.Struct({
  name: Schema.String,
  join: Schema.String,
  expires: Schema.Int,
  reach: Schema.Array(InviteReach),
}).annotate({ identifier: "Machine.Invite" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Invite = String /* typeof Invite.Type */; // original: type Invite = typeof Invite.Type

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The machines API: other computers this server works on through their workers. Behind the machines flag.
 * Experimental: may change without compatibility guarantees.
 */



/** A worker version: `major.minor.patch` in ASCII digits with no leading zeros, as the worker's `parse_version` reads it. */
/** How an update waits for work in progress: `drain` lets it finish and refuses new work; `force` stops it. */
/**
 * Where an update is: fetching and verifying the new version, staged and waiting for work in progress, exiting so the
 * supervisor starts the new version, or already on that version.
 */
/** Why the server refused a worker that proved its key: it cannot serve the worker's first message. */
/** How an online machine's worker is connected to this server. */
/** A URL the machine's worker can dial this server at. */
/** A way a join string tells the worker to reach this server. `iroh` dials the join string's `home` key. */
/** The worker's first answer to an update, and the work in progress a draining update waits for. */"#;
