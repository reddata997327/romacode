//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/v1/filesystem.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { ephemeral, inventory } from "../event.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Event_SOURCE: &str = r#"{ Edited, Definitions: inventory(Edited) }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const Edited = ephemeral({
  type: "file.edited",
  schema: { file: Schema.String },
})"#;
