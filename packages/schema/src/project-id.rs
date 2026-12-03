//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/project-id.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { statics } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ProjectID_SOURCE: &str = r#"Schema.String.pipe(
  Schema.brand("Project.ID"),
  Schema.annotate({ identifier: "Project.ID" }),
  statics((schema) => ({ global: schema.make("global") })),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ProjectID = String /* typeof ProjectID.Type */; // original: type ProjectID = typeof ProjectID.Type
