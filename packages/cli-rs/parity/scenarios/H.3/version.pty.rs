//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/H.3/version.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `--version` under a terminal: the same line on screen, no OSC sequences, exit 0.

export default definePty({
  args: ["--version"],
  cols: 40,
  rows: 4,
  steps: [{ until: { screen: "romacode v" }, checkpoint: "version" }],
  exits: true,
})"#;
