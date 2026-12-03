//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.p/text-validate.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { demo, press } from "./demo"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// An initial value, a validation error that clears on the next key, the default value for an empty
// answer, and a required field, cancelled with a lone Escape.


export default definePty({
  args: [],
  command: demo("text-validate"),
  cols: 60,
  rows: 16,
  steps: [
    { until: { screen: "Port" }, settle: 250, checkpoint: "initial" },
    press("x\r", "invalid", "Expected a number"),
    press("\x7f", "fixed"),
    press("\x15\r", "default", "Required"),
    press("\r", "required"),
    press("\x1b", "escape", "Cancelled"),
  ],
  exits: true,
})"#;
