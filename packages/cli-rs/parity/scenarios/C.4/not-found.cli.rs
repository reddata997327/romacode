//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.4/not-found.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { openapi } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// An operation the document does not have. TS hides the message in the cause of an `UnknownError` and a
// stack trace; Rust prints it (C40-handler-errors). Only the exit and the requests are compared.


export default defineCli({
  args: ["api", "session.nope"],
  server: { routes: [openapi] },
  stderrLines: 0,
})"#;
