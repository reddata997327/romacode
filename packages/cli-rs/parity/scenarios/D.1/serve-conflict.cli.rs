//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/D.1/serve-conflict.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { env } from "./ts"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `serve --service --stdio` fails before it starts anything ("--service and --stdio cannot be combined").


export default defineCli({ args: ["serve", "--service", "--stdio"], env })"#;
