//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/M.1/replay-limit-zero.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `--replay-limit 0` is rejected before anything is drawn.

export default definePty({
  args: ["mini", "--replay-limit", "0"],
  cols: 80,
  rows: 6,
  server: { routes: [] },
  steps: [{ until: { screen: "Error" }, settle: 300, checkpoint: "error" }],
  exits: true,
})"#;
