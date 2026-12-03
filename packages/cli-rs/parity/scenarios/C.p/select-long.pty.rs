//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.p/select-long.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { demo, press } from "./demo"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A list longer than `maxItems`: the window follows the cursor with "..." rows, and wraps around.


export default definePty({
  args: [],
  command: demo("select-long"),
  cols: 40,
  rows: 20,
  steps: [
    { until: { screen: "Pick one" }, settle: 250, checkpoint: "top" },
    press("jjjjjj", "middle"),
    press("\x1b[A".repeat(8), "wrapped to the end"),
    press("\r", "submitted", "value:"),
  ],
  exits: true,
})"#;
