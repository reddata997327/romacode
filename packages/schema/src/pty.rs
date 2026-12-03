//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { optional } from "./schema.js"
//   import { ephemeral, inventory } from "./event.js"
//   import { ascending } from "./identifier.js"
//   import { NonNegativeInt, PositiveInt, statics } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ID_SOURCE: &str = r#"IDSchema.pipe(
  statics((schema: typeof IDSchema) => {
    const create = () => schema.make("pty_" + ascending())
    return {
      create,
      ascending: (id?: string) => (id === undefined ? create() : schema.make(id)),
    }
  }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ID = String /* typeof ID.Type */; // original: type ID = typeof ID.Type
pub const Info_SOURCE: &str = r#"Schema.Struct({
  id: ID,
  title: Schema.String,
  command: Schema.String,
  args: Schema.Array(Schema.String),
  cwd: Schema.String,
  status: Schema.Literals(["running", "exited"]),
  pid: NonNegativeInt,
  exitCode: optional(NonNegativeInt),
}).annotate({ identifier: "Pty" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Info = String; // original interface had only unsupported members
pub const Event_SOURCE: &str = r#"{ Created, Updated, Exited, Deleted, Definitions: inventory(Created, Updated, Exited, Deleted) }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const CreateInput_SOURCE: &str = r#"Schema.Struct({
  command: optional(Schema.String),
  args: optional(Schema.Array(Schema.String)),
  cwd: optional(Schema.String),
  title: optional(Schema.String),
  env: optional(Schema.Record(Schema.String, Schema.String)),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CreateInput = String; // original interface had only unsupported members
pub const UpdateInput_SOURCE: &str = r#"Schema.Struct({
  title: optional(Schema.String),
  size: optional(
    Schema.Struct({
      rows: PositiveInt,
      cols: PositiveInt,
    }),
  ),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type UpdateInput = String; // original interface had only unsupported members

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const IDSchema = Schema.String.check(Schema.isStartingWith("pty")).pipe(
  Schema.brand("PtyID"),
  Schema.annotate({ identifier: "Pty.ID" }),
)



const Created = ephemeral({ type: "pty.created", schema: { info: Info } })
const Updated = ephemeral({ type: "pty.updated", schema: { info: Info } })
const Exited = ephemeral({ type: "pty.exited", schema: { id: ID, exitCode: NonNegativeInt } })
const Deleted = ephemeral({ type: "pty.deleted", schema: { id: ID } })"#;
