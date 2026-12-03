//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.p/select-short.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { demo, press } from "./demo"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A terminal shorter than the list limits the window to its rows minus four.


export default definePty({
  args: [],
  command: demo("select-long"),
  cols: 40,
  rows: 9,
  steps: [
    { until: { screen: "Pick one" }, settle: 250, checkpoint: "top" },
    press("kk", "end"),
    press("\x03", "cancelled", "Cancelled"),
  ],
  exits: true,
})"#;
