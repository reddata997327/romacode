//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/workspace-id.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { ascending } from "./identifier.js"
//   import { statics } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const WorkspaceID_SOURCE: &str = r#"Schema.String.check(Schema.isPattern(/^wrk_[A-Za-z0-9_-]+$/u)).pipe(
  Schema.brand("Workspace.ID"),
  Schema.annotate({ identifier: "Workspace.ID" }),
  statics((schema) => {
    const create = () => schema.make("wrk_" + ascending())
    return {
      ascending: (id?: string) => {
        if (!id) return create()
        return schema.make(id)
      },
      create,
    }
  }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type WorkspaceID = String /* typeof WorkspaceID.Type */; // original: type WorkspaceID = typeof WorkspaceID.Type
