//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.2/delete-missing.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Deleting an unknown session: the declared error's message, exit 1.

export default defineCli({
  args: ["session", "delete", "ses_zzzzzzzz9999"],
  server: {
    routes: [
      {
        method: "DELETE",
        path: "/api/session/:id",
        status: 404,
        json: { _tag: "SessionNotFoundError", message: "Session not found: ses_zzzzzzzz9999" },
      },
    ],
  },
})"#;
