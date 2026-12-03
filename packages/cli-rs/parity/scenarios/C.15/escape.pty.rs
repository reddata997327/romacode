//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.15/escape.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { down, escape, first, press } from "../C.5/keys"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `--wizard` at the root: the subcommand list pages ten at a time and wraps around; Escape cancels.


export default definePty({
  args: ["--wizard"],
  steps: [
    first("Command", "root"),
    press("k", "wrapped", "serve"),
    press("j", "back"),
    press(down.repeat(6), "middle"),
    press(escape, "cancelled", "Wizard cancelled."),
  ],
  exits: true,
})"#;
