//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.15/enum.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { list, location, sessions } from "../C.2/fixture"
//   import { down, enter, first, press } from "../C.5/keys"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `session list --wizard`: an integer flag (a non-number beeps, a number is kept) and a choice flag.



export default definePty({
  args: ["session", "list", "--wizard"],
  server: { routes: [location, list(sessions)] },
  steps: [
    first("(--max-count)?", "max-count"),
    press("y", "max-count-empty", "(--max-count) ›"),
    press("x2", "max-count-typed"),
    press(enter, "format", "Set Output format (--format)?"),
    press("y", "format-choices", "table"),
    press(down, "format-json"),
    press(enter, "ready", "Run this command?"),
    press(enter, "ran", "ses_"),
  ],
  exits: true,
  requests: true,
})"#;
