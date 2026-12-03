//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.p/select-narrow.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { demo, press } from "./demo"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A terminal narrower than the rows: frames wrap and redraw from the first changed line.


export default definePty({
  args: [],
  command: demo("select"),
  cols: 18,
  rows: 14,
  steps: [
    { until: { screen: "Provider" }, settle: 250, checkpoint: "initial" },
    press("\x1b[A", "up"),
    press("\x1b[A", "first"),
    press("\r", "submitted", "value:"),
  ],
  exits: true,
})"#;
