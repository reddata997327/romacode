//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/location.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema, Struct } from "effect"
//   import { AbsolutePath, optional } from "./schema.js"
//   import { ProjectID } from "./project-id.js"
//   import { WorkspaceID } from "./workspace-id.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Ref = String; // original interface had only unsupported members
pub const Ref_SOURCE: &str = r#"Schema.Struct({
  directory: AbsolutePath,
  workspaceID: optional(WorkspaceID),
}).annotate({ identifier: "Location.Ref" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const PublicRef_SOURCE: &str = r#"Schema.Struct(Struct.omit(Ref.fields, ["workspaceID"])).annotate({
  identifier: "Location.PublicRef",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type PublicRef = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default)]
pub struct Info {
}

impl Info {
}
pub const PublicInfo_SOURCE: &str = r#"Schema.Struct(Struct.omit(Info.fields, ["workspaceID"])).annotate({
  identifier: "Location.PublicInfo",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type PublicInfo = String; // original interface had only unsupported members
pub fn response(_data: S) {
    // return Schema.Struct({ location: PublicRef, data })
}
