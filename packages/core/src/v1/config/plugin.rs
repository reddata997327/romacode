//! Rust counterpart of the TypeScript module `romacode/packages/core/src/v1/config/plugin.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Options_SOURCE: &str = r#"Schema.Record(Schema.String, Schema.Unknown)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Options = String /* Schema.Schema.Type<typeof Options> */; // original: type Options = Schema.Schema.Type<typeof Options>
pub const Spec_SOURCE: &str = r#"Schema.Union([Schema.String, Schema.mutable(Schema.Tuple([Schema.String, Options]))])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Spec = String /* Schema.Schema.Type<typeof Spec> */; // original: type Spec = Schema.Schema.Type<typeof Spec>
