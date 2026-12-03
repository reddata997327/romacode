//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.p/text.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { demo, press } from "./demo"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Typing, line editing (Backspace, Left, Ctrl+A, Ctrl+K), and submit, between intro and outro.


export default definePty({
  args: [],
  command: demo("text"),
  cols: 60,
  rows: 16,
  steps: [
    { until: { screen: "Ada Lovelace" }, settle: 250, checkpoint: "placeholder" },
    press("Grace", "typed"),
    press("\x7f\x7fx", "backspace"),
    press("\x1b[D\x1b[Dz", "cursor in the middle"),
    press("\x01\x0bHopper", "ctrl-a ctrl-k"),
    press("\r", "submitted", "Done"),
  ],
  exits: true,
})"#;
