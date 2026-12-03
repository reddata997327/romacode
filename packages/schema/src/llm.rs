//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/llm.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const FinishReason_SOURCE: &str = r#"Schema.Literals(["stop", "length", "tool-calls", "content-filter", "error", "unknown"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type FinishReason = String /* typeof FinishReason.Type */; // original: type FinishReason = typeof FinishReason.Type
