//! Rust counterpart of the TypeScript module `romacode/script/generate.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { $ } from "bun"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"await $`bun run generate`.cwd("packages/protocol")

await $`bun run generate`.cwd("services/site")

await $`./script/format.ts`"#;
