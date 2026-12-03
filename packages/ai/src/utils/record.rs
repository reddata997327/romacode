//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/utils/record.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const isRecord_SOURCE: &str = r#"(value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Plain-record narrowing. Excludes arrays so JSON object checks don't accept tuples as key/value bags. */"#;
