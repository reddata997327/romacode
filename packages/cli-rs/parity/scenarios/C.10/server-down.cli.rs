//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/server-down.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { nowMask } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The server cannot be reached: the connection error as a JSON envelope, exit 1.


export default defineCli({
  args: ["run", "--format", "json", "hello", "--server", "http://127.0.0.1:9"],
  // The cause after the address is the HTTP stack's own text (Bun's fetch, reqwest).
  masks: [nowMask, { pattern: /(Could not reach server at [^ ]+:) .*?"\}/, replacement: '$1 <cause>"}' }],
  stderrLines: 0,
})"#;
