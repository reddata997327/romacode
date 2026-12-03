//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.p/spinner-cancel.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { demo } from "./demo"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Ctrl+C while a spinner runs: Clack prints its cancel message as a success line and exits with 0.


export default definePty({
  args: [],
  command: demo("spinner-wait"),
  cols: 50,
  rows: 8,
  steps: [
    { until: { screen: "Waiting" } },
    { keys: "\x03", until: { screen: "Canceled" }, settle: 300, checkpoint: "cancelled" },
  ],
  exits: true,
})"#;
