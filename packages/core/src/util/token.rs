//! Rust counterpart of the TypeScript module `romacode/packages/core/src/util/token.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const estimate_SOURCE: &str = r#"(input: string) => Math.max(0, Math.round(input.length / CHARS_PER_TOKEN))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
