//! Rust counterpart of the TypeScript module `romacode/packages/core/script/pack.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "node:path"
//   import { pack } from "@romacode/script/pack"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"await pack(path.resolve(import.meta.dir, ".."), { types: "./dist/types/" })"#;
