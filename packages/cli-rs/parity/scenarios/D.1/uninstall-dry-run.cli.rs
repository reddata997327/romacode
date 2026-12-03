//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/D.1/uninstall-dry-run.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { env } from "./ts"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `uninstall --dry-run` lists what it would remove from the sandbox's roots and changes nothing.


export default defineCli({ args: ["uninstall", "--dry-run"], env })"#;
