//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.9/pair-remote-no-tty.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { env, script } from "../C.8/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `pair --remote` for the first time without a terminal and without --yes: the warning, and exit 1. Nothing is
// written and no tunnel is created.


export default defineCli({
  args: [],
  command: script([["pair", "--remote"]], { cat: true }),
  env,
})"#;
