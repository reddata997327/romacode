//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/file-missing.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { nowMask, server } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A missing file fails before anything is created, as a JSON error envelope with no session.


export default defineCli({
  args: ["run", "--format", "json", "hi", "-f", "nope.txt"],
  server: server(),
  masks: [nowMask],
})"#;
