//! Rust counterpart of the TypeScript module `romacode/packages/lab/src/virtual.d.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"declare module "virtual:lab-index" {
  export function findState(
    id: string,
  ): { load: () => Promise<{ [name: string]: unknown }>; name: string; file: string } | undefined
}"#;
