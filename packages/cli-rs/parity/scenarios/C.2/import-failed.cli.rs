//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.2/import-failed.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { importFile, location } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A failed import: the error escapes the TS handler (C40-handler-errors), so only its first stderr line,
// which carries the message, is compared; the rest is a JavaScript stack trace.


export default defineCli({
  args: ["session", "import", importFile],
  server: {
    routes: [location, { method: "POST", path: "/api/experimental/session/import", status: 500, json: {} }],
  },
  stderrLines: 1,
})"#;
