//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/no-message.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { server } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Only white space, a BOM included, and empty stdin: an error, exit 1, nothing created.


export default defineCli({ args: ["run", " \uFEFF\u3000 "], server: server() })"#;
