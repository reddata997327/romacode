//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/token-usage.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Info = String; // original interface had only unsupported members
pub const Info_SOURCE: &str = r#"Schema.Struct({
  input: Schema.Finite,
  output: Schema.Finite,
  reasoning: Schema.Finite,
  cache: Schema.Struct({
    read: Schema.Finite,
    write: Schema.Finite,
  }),
}).annotate({ identifier: "TokenUsage.Info" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn total(_tokens: Info) {
    // return tokens.input + tokens.output + tokens.reasoning + tokens.cache.read + tokens.cache.write
}
