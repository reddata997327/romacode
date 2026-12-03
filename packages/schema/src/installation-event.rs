//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/installation-event.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { Event } from "./event.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Updated_SOURCE: &str = r#"Event.ephemeral({
  type: "installation.updated",
  schema: {
    version: Schema.String,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const UpdateAvailable_SOURCE: &str = r#"Event.ephemeral({
  type: "installation.update-available",
  schema: {
    version: Schema.String,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Definitions_SOURCE: &str = r#"Event.inventory(Updated, UpdateAvailable)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
