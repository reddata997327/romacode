//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.15/piped-empty.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `debug --wizard` with nothing on stdin: the subcommand select meets the end of input, so the wizard is
// cancelled with exit 0 and nothing runs.

export default defineCli({ args: ["debug", "--wizard"], stdin: "" })"#;
