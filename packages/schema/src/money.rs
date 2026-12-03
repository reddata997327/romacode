//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/money.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { statics } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const USD_SOURCE: &str = r#"Schema.Finite.pipe(
  Schema.brand("Money.USD"),
  Schema.annotate({ identifier: "Money.USD" }),
  statics((schema) => ({ zero: schema.make(0) })),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type USD = String /* typeof USD.Type */; // original: type USD = typeof USD.Type
pub const USDPerMillionTokens_SOURCE: &str = r#"Schema.Finite.pipe(
  Schema.brand("Money.USDPerMillionTokens"),
  Schema.annotate({ identifier: "Money.USDPerMillionTokens" }),
  statics((schema) => ({ zero: schema.make(0) })),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type USDPerMillionTokens = String /* typeof USDPerMillionTokens.Type */; // original: type USDPerMillionTokens = typeof USDPerMillionTokens.Type
