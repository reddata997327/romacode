//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/config/worktree.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Info_SOURCE: &str = r#"Schema.Struct({
  directory: Schema.Trim.pipe(Schema.check(Schema.isNonEmpty())).annotate({
    description: "Parent directory for new worktrees, relative to the project's primary checkout when not absolute",
  }),
}).annotate({ identifier: "Config.Worktree" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Info = String; // original interface had only unsupported members
