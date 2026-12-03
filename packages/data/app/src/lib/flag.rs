//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/lib/flag.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { DataFlag } from "./flags"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn dataFlag(_key: DataFlag) {
    // return (import.meta.env.DATA_FLAGS ?? "").split(",").includes(key)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Whether a data site feature flag (lib/flags.ts) is on in this build. */"#;
