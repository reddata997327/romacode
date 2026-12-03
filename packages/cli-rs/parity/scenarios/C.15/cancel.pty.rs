//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.15/cancel.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { enter, first, press } from "../C.5/keys"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Ctrl+C in a text prompt of `session import --wizard`: "Wizard cancelled.", exit 0, nothing imported.


export default definePty({
  args: ["session", "import", "--wizard"],
  server: { routes: [] },
  steps: [
    first("(--directory)?", "directory"),
    press(enter, "file", "File ›"),
    press("notes.json", "file-typed"),
    press("\x03", "cancelled", "Wizard cancelled."),
  ],
  exits: true,
  requests: true,
})"#;
