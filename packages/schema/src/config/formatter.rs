//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/config/formatter.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { optional } from "../schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct Entry {
}

impl Entry {
}
pub const Info_SOURCE: &str = r#"Schema.Union([Schema.Boolean, Schema.Record(Schema.String, Entry)])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
