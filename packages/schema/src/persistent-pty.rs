//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/persistent-pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { ephemeral, inventory } from "./event.js"
//   import { Pty } from "./pty.js"
//   import { NonNegativeInt, PositiveInt, optional } from "./schema.js"
//   import { Session } from "./session.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Info_SOURCE: &str = r#"Schema.Struct({
  ...Pty.Info.fields,
  sessionID: Session.ID,
  userTitle: Schema.NullOr(Schema.String),
  foregroundProcess: Schema.NullOr(Schema.String),
  size: Schema.Struct({ cols: PositiveInt, rows: PositiveInt }),
  output: Schema.Struct({ head: NonNegativeInt, tail: NonNegativeInt }),
}).annotate({ identifier: "PersistentPty.Info" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Info = String; // original interface had only unsupported members
pub const Handoff_SOURCE: &str = r#"Schema.Struct({
  directory: Schema.String,
  instanceID: Schema.String,
  ticket: Schema.String,
  expiresAt: Schema.Number,
}).annotate({ identifier: "PersistentPty.Handoff" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Handoff = String; // original interface had only unsupported members
pub const CreateInput_SOURCE: &str = r#"Schema.Struct({
  command: optional(Schema.String),
  args: Schema.Array(Schema.String),
  cwd: optional(Schema.String),
  title: Schema.String,
  env: Schema.Record(Schema.String, Schema.String),
  size: optional(Schema.Struct({ cols: PositiveInt, rows: PositiveInt })),
}).annotate({ identifier: "PersistentPty.CreateInput" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CreateInput = String; // original interface had only unsupported members
pub const UpdateInput_SOURCE: &str = r#"Schema.Struct({
  attachmentID: optional(Schema.String),
  size: optional(Schema.Struct({ cols: PositiveInt, rows: PositiveInt })),
  title: optional(Schema.NullOr(Schema.String)),
}).annotate({ identifier: "PersistentPty.UpdateInput" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type UpdateInput = String; // original interface had only unsupported members
pub const Snapshot_SOURCE: &str = r#"Schema.Struct({
  info: Info,
  text: Schema.String,
  checkpoint: Schema.Uint8Array,
  cursor: Schema.Struct({ x: NonNegativeInt, y: NonNegativeInt }),
}).annotate({ identifier: "PersistentPty.Snapshot" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Snapshot = String; // original interface had only unsupported members
pub const ReadLines_SOURCE: &str = r#"PositiveInt.check(Schema.isLessThanOrEqualTo(65535)).annotate({
  identifier: "PersistentPty.ReadLines",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ReadResult_SOURCE: &str = r#"Schema.Struct({
  ptyID: Pty.ID,
  title: Schema.String,
  cwd: Schema.String,
  foregroundProcess: Schema.NullOr(Schema.String),
  screen: Schema.Struct({
    text: Schema.String,
    cols: PositiveInt,
    rows: PositiveInt,
    cursor: Snapshot.fields.cursor,
  }),
}).annotate({ identifier: "PersistentPty.ReadResult" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ReadResult = String; // original interface had only unsupported members
pub const Added_SOURCE: &str = r#"ephemeral({ type: "persistent-pty.added", schema: { sessionID: Session.ID, terminal: Info } })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Removed_SOURCE: &str = r#"ephemeral({ type: "persistent-pty.removed", schema: { sessionID: Session.ID, ptyID: Pty.ID } })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Updated_SOURCE: &str = r#"ephemeral({ type: "persistent-pty.updated", schema: { sessionID: Session.ID, terminal: Info } })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Event_SOURCE: &str = r#"{ Added, Removed, Updated, Definitions: inventory(Added, Removed, Updated) }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
