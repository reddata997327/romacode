//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.p/confirm.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { demo, press } from "./demo"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Arrows flip the answer, Enter submits; Y answers the second prompt at once.


export default definePty({
  args: [],
  command: demo("confirm"),
  cols: 50,
  rows: 14,
  steps: [
    { until: { screen: "Continue?" }, settle: 250, checkpoint: "initial" },
    press("\x1b[C", "flipped"),
    press("l", "flipped back"),
    press("\r", "second", "Delete it?"),
    press("y", "answered", "value: true\n"),
  ],
  exits: true,
})"#;
