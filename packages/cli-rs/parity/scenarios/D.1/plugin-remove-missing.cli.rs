//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/D.1/plugin-remove-missing.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { env } from "./ts"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `plugin remove` of a package that no config lists: nothing is written.


export default defineCli({ args: ["plugin", "remove", "not-configured"], env })"#;
