//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/workspace.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { WorkspaceEvent } from "./workspace-event.js"
//   import { WorkspaceID } from "./workspace-id.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ID_SOURCE: &str = r#"WorkspaceID"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ID = WorkspaceID; // original: type ID = WorkspaceID
pub const DestroyResult_SOURCE: &str = r#"Schema.Struct({
  destroyed: Schema.Boolean.annotate({
    description: "True when this request transitioned the workspace from existing to destroyed.",
  }),
}).annotate({
  identifier: "WorkspaceDestroyResult",
  description: "Reports whether this request destroyed an existing workspace.",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type DestroyResult = String; // original interface had only unsupported members
pub const Event_SOURCE: &str = r#"WorkspaceEvent"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
