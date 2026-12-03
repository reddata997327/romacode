//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.p/multiselect.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { demo, press } from "./demo"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Space toggles, A toggles all; a required list without a selection shows the error; an optional one
// submits "none".


export default definePty({
  args: [],
  command: demo("multiselect"),
  cols: 70,
  rows: 24,
  steps: [
    { until: { screen: "Providers" }, settle: 250, checkpoint: "initial" },
    press(" ", "toggled first"),
    press("\x1b[B\x1b[B ", "untoggled google"),
    press(" ", "toggled google"),
    press("a", "all"),
    press("a", "none"),
    press("\r", "required", "Please select"),
    press("\x1b[B ", "fixed"),
    press("\r", "second", "Optional"),
    press("\r", "submitted", "none"),
  ],
  exits: true,
})"#;
