//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.p/password.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { demo, press } from "./demo"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Masked input with the cursor moved left, a required error, then submit.


export default definePty({
  args: [],
  command: demo("password"),
  cols: 50,
  rows: 10,
  steps: [
    { until: { screen: "API key" }, settle: 250 },
    press("\r", "required", "Required"),
    press("s3cret", "typed"),
    press("\x1b[D\x1b[D", "cursor"),
    press("\r", "submitted", "value:"),
  ],
  exits: true,
})"#;
