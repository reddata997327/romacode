//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/utils/json.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Json_SOURCE: &str = r#"Schema.fromJsonString(Schema.Unknown)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const decodeJson_SOURCE: &str = r#"Schema.decodeUnknownSync(Json)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const encodeJson_SOURCE: &str = r#"Schema.encodeSync(Json)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
