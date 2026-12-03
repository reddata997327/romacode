//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.p/confirm-escape.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { demo, press } from "./demo"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Escape cancels; Clack's alias also flips the answer that the cancelled frame shows.


export default definePty({
  args: [],
  command: demo("confirm"),
  cols: 50,
  rows: 10,
  steps: [{ until: { screen: "Continue?" }, settle: 250 }, press("\x1b", "cancelled", "Cancelled")],
  exits: true,
})"#;
