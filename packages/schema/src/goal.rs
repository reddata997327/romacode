//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/goal.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { Rpc } from "./rpc.js"
//   import { optional } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Status_SOURCE: &str = r#"Schema.Literals(["active", "paused", "complete"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Status = String /* typeof Status.Type */; // original: type Status = typeof Status.Type
pub type State = String; // original interface had only unsupported members
pub const State_SOURCE: &str = r#"Schema.Struct({
  id: Schema.String,
  objective: Schema.String,
  status: Status,
  /** Why the goal last changed: the reviewer's reason, or what paused it. */
  reason: optional(Schema.String),
  /** Continuations sent since the goal was set or last resumed. */
  rounds: Schema.Number,
  /** A backstop for loops that stall detection misses. */
  maxRounds: Schema.Number,
  /** Rounds in a row without progress: no tool calls, or the same reason as the round before. */
  stalls: optional(Schema.Number),
  /** The server process that armed the goal. */
  boot: Schema.String,
  updatedAt: Schema.Number,
}).annotate({ identifier: "Goal.State" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Definition_SOURCE: &str = r#"Rpc.define({
  id: "romacode.goal",
  methods: {
    get: {
      input: Schema.toStandardSchemaV1(Schema.Struct({ sessionID: Schema.String })),
      output: Schema.toStandardSchemaV1(Schema.NullOr(State)),
    },
  },
  events: {
    changed: {
      schema: Schema.toStandardSchemaV1(Schema.Struct({ sessionID: Schema.String, goal: Schema.NullOr(State) })),
    },
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The `/goal` plugin's RPC. Clients read a Session's goal with `get` and keep it current from `changed`, which the
 * plugin publishes in the Session's Location on every write. A Session's goal is its own: children and forks start
 * without one. The schemas are Standard Schemas too, so Promise clients can call it.
 */"#;
