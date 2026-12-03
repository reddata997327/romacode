//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.p/text-piped.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { demo } from "./demo"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Keys from a pipe drive the prompt as typed keys do; the frames keep their cursor movements and
// carry no colors. `\r` submits (a piped `\n` would only end readline's line, as in Clack).


export default defineCli({ args: [], command: demo("text"), stdin: "Ad\x7fda\r" })"#;
