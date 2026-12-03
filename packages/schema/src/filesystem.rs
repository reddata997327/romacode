//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/filesystem.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { optional } from "./schema.js"
//   import { ephemeral, inventory } from "./event.js"
//   import { AbsolutePath, NonNegativeInt, PositiveInt, RelativePath } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Event_SOURCE: &str = r#"{ Changed, Definitions: inventory(Changed) }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Entry = String; // original interface had only unsupported members
pub const Entry_SOURCE: &str = r#"Schema.Struct({
  path: RelativePath,
  type: Schema.Literals(["file", "directory"]),
}).annotate({ identifier: "FileSystem.Entry" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Submatch = String; // original interface had only unsupported members
pub const Submatch_SOURCE: &str = r#"Schema.Struct({
  text: Schema.String,
  start: NonNegativeInt,
  end: NonNegativeInt,
}).annotate({ identifier: "FileSystem.Submatch" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Match = String; // original interface had only unsupported members
pub const Match_SOURCE: &str = r#"Schema.Struct({
  entry: Entry,
  line: PositiveInt,
  offset: NonNegativeInt,
  text: Schema.String,
  submatches: Schema.Array(Submatch),
}).annotate({ identifier: "FileSystem.Match" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default)]
pub struct FindInput {
}

impl FindInput {
}
pub type Write = String; // original interface had only unsupported members
pub const Write_SOURCE: &str = r#"Schema.Struct({
  path: AbsolutePath,
}).annotate({ identifier: "FileSystem.Write" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const Changed = ephemeral({
  type: "filesystem.changed",
  schema: {
    file: Schema.String,
    event: Schema.Literals(["add", "change", "unlink"]),
  },
})



) {}"#;
