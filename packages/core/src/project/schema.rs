//! Rust counterpart of the TypeScript module `romacode/packages/core/src/project/schema.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { Project } from "@romacode/schema/project"
//   import { AbsolutePath } from "../schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ID_SOURCE: &str = r#"Project.ID"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ID = String /* typeof ID.Type */; // original: type ID = typeof ID.Type
pub const Current_SOURCE: &str = r#"Project.Current"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Current = String /* typeof Current.Type */; // original: type Current = typeof Current.Type
pub const Info_SOURCE: &str = r#"Project.Info"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Info = String; // original interface had only unsupported members
pub const UpdateInput_SOURCE: &str = r#"Project.UpdateInput"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type UpdateInput = String /* typeof UpdateInput.Type */; // original: type UpdateInput = typeof UpdateInput.Type
pub const Event_SOURCE: &str = r#"Project.Event"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Vcs_SOURCE: &str = r#"Schema.Struct({
  type: Project.Vcs,
  store: AbsolutePath,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Vcs = String /* typeof Vcs.Type */; // original: type Vcs = typeof Vcs.Type
