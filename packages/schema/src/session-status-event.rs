//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/session-status-event.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { optional } from "./schema.js"
//   import { Event } from "./event.js"
//   import { NonNegativeInt } from "./schema.js"
//   import { SessionID } from "./session-id.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Info_SOURCE: &str = r#"Schema.Union([
  Schema.Struct({
    type: Schema.Literal("idle"),
  }),
  Schema.Struct({
    type: Schema.Literal("retry"),
    attempt: NonNegativeInt,
    message: Schema.String,
    action: optional(
      Schema.Struct({
        reason: Schema.String,
        provider: Schema.String,
        title: Schema.String,
        message: Schema.String,
        label: Schema.String,
        link: optional(Schema.String),
      }),
    ),
    next: NonNegativeInt,
  }),
  Schema.Struct({
    type: Schema.Literal("busy"),
  }),
]).annotate({ identifier: "SessionStatus" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Info = String /* Schema.Schema.Type<typeof Info> */; // original: type Info = Schema.Schema.Type<typeof Info>
pub const Status_SOURCE: &str = r#"Event.ephemeral({
  type: "session.status",
  // The bare SessionStatus identifier belongs to the status union above.
  identifier: "SessionStatusUpdated",
  schema: {
    sessionID: SessionID,
    status: Info,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Idle_SOURCE: &str = r#"Event.ephemeral({
  type: "session.idle",
  schema: {
    sessionID: SessionID,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Definitions_SOURCE: &str = r#"Event.inventory(Status, Idle)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
