//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.p/autocomplete-empty.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { demo, press } from "./demo"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// No match: Enter submits nothing (`undefined`); Escape on another run cancels.


export default definePty({
  args: [],
  command: demo("autocomplete"),
  cols: 60,
  rows: 20,
  steps: [
    { until: { screen: "Search" }, settle: 250 },
    press("zzz", "no matches", "No matches"),
    press("\r", "submitted", "value:"),
  ],
  exits: true,
})"#;
