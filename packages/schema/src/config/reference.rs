//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/config/reference.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { optional } from "../schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct Git {
}

impl Git {
}
#[derive(Debug, Clone, Default)]
pub struct Local {
}

impl Local {
}
pub const Entry_SOURCE: &str = r#"Schema.Union([Schema.String, Git, Local])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Entry = String /* typeof Entry.Type */; // original: type Entry = typeof Entry.Type
pub const Info_SOURCE: &str = r#"Schema.Record(Schema.String, Entry)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Info = String /* typeof Info.Type */; // original: type Info = typeof Info.Type
