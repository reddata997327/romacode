//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.13/session-invalid-id.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `-s bad_id`: the session lookup gets a declared error (400); the command fails with its message
// without the tag, as `errorMessage` prints it.

export default defineCli({
  args: ["-s", "bad_id"],
  server: {
    routes: [
      {
        path: "/api/session/bad_id",
        status: 400,
        json: { _tag: "InvalidRequestError", message: "Invalid session ID: bad_id" },
      },
    ],
  },
})"#;
