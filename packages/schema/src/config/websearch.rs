//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/config/websearch.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { WebSearch } from "../websearch.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct Info {
}

impl Info {
}
pub const Selection_SOURCE: &str = r#"Schema.Union([Schema.Literal(false), Info])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Selection = String /* typeof Selection.Type */; // original: type Selection = typeof Selection.Type
