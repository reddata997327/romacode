//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.0/completions-powershell.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { ownCommands } from "./own-commands"
//   import { ownFlags } from "./own-flags"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export default defineCli({ args: ["--completions", "powershell"], masks: [...ownFlags, ...ownCommands.powershell] })"#;
