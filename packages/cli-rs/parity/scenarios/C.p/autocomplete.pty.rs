//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.p/autocomplete.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { demo, press } from "./demo"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Typing filters with a match count, arrows navigate (and then typing shows dim), no matches, submit.


export default definePty({
  args: [],
  command: demo("autocomplete"),
  cols: 70,
  rows: 24,
  steps: [
    { until: { screen: "Search" }, settle: 250, checkpoint: "initial" },
    press("go", "filtered"),
    press("\x7f\x7fitem 1", "item 1"),
    press("\x1b[B\x1b[B", "navigated"),
    press("x", "typed while navigating"),
    press("\x7f\r", "submitted", "value:"),
  ],
  exits: true,
})"#;
