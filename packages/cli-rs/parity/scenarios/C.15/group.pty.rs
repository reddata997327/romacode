//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.15/group.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { down, enter, first, press } from "../C.5/keys"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `debug --wizard`: picks a subcommand, then sets its optional choice argument, and runs the command.


export default definePty({
  args: ["debug", "--wizard"],
  steps: [
    first("Command", "command"),
    press(down + down + down, "paths"),
    press(enter, "set-name", "Set Name?"),
    press("y", "name", "db"),
    press(down, "name-home"),
    press(enter, "ready", "Run this command?"),
    press(enter, "ran", "home"),
  ],
  exits: true,
})"#;
