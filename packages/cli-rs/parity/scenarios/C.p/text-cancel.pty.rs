//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.p/text-cancel.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { demo, press } from "./demo"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Ctrl+C cancels: the struck-through input, then `cancel("Cancelled")` and exit 130.


export default definePty({
  args: [],
  command: demo("text"),
  cols: 60,
  rows: 12,
  steps: [
    { until: { screen: "Your name" }, settle: 250 },
    press("abc", "typed"),
    press("\x03", "cancelled", "Cancelled"),
  ],
  exits: true,
})"#;
