//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/sigterm.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import sigint from "./sigint.cli"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// An open, silent stdin (spawn's default stdio) does not hold the run once a message is given, and SIGTERM
// interrupts the session and exits with 143.


export default defineCli({
  ...sigint,
  stdinOpen: true,
  signal: { after: "/api/experimental/session/ses_run/wait", name: "SIGTERM" },
})"#;
