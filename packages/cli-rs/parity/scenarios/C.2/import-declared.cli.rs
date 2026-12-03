//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.2/import-declared.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { importFile, location } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A declared error from the import (400 with a message): TS reads the raw response, so it fails with the status
// text, not the message. Only the first stderr line is compared; the rest is a JavaScript stack trace.


export default defineCli({
  args: ["session", "import", importFile],
  server: {
    routes: [
      location,
      {
        method: "POST",
        path: "/api/experimental/session/import",
        status: 400,
        json: { _tag: "BadRequest", message: "Invalid session data" },
      },
    ],
  },
  stderrLines: 1,
})"#;
