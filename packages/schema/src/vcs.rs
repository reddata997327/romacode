//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/vcs.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { NonNegativeInt, optional } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Branch_SOURCE: &str = r#"Schema.Struct({
  current: optional(Schema.String),
  default: optional(Schema.String),
}).annotate({ identifier: "Vcs.Branch" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Branch = String; // original interface had only unsupported members
pub const Info_SOURCE: &str = r#"Schema.Struct({
  provider: optional(Schema.String),
  branch: Branch,
}).annotate({ identifier: "Vcs.Info" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Info = String; // original interface had only unsupported members
pub const BranchList_SOURCE: &str = r#"Schema.Array(Schema.String).annotate({ identifier: "Vcs.BranchList" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type BranchList = String /* typeof BranchList.Type */; // original: type BranchList = typeof BranchList.Type
pub const Base_SOURCE: &str = r#"Schema.Struct({
  name: Schema.String,
  ref: Schema.String,
  source: Schema.Literals(["reflog", "default"]),
}).annotate({ identifier: "Vcs.Base" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Base = String; // original interface had only unsupported members
pub const Mode_SOURCE: &str = r#"Schema.Literals(["working", "branch", "committed"]).annotate({ identifier: "Vcs.Mode" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Mode = String /* typeof Mode.Type */; // original: type Mode = typeof Mode.Type
pub const Untracked_SOURCE: &str = r#"Schema.Literals(["files", "folders"]).annotate({ identifier: "Vcs.Untracked" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Untracked = String /* typeof Untracked.Type */; // original: type Untracked = typeof Untracked.Type
pub const FileStatus_SOURCE: &str = r#"Schema.Struct({
  file: Schema.String,
  additions: NonNegativeInt,
  deletions: NonNegativeInt,
  status: Schema.Literals(["added", "deleted", "modified"]),
}).annotate({ identifier: "Vcs.FileStatus" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type FileStatus = String; // original interface had only unsupported members

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** How a diff lists untracked files: one by one, or each untracked folder as one `dir/` entry. */"#;
