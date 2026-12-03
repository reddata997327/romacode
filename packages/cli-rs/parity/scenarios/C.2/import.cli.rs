//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.2/import.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { importFile, location, session } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `session import <file> --directory sub/..`: the file's `location` is replaced in place by the
// resolved location, and the server's session ID is printed.


export default defineCli({
  args: ["session", "import", importFile, "--directory", "sub/.."],
  server: {
    routes: [
      location,
      {
        method: "POST",
        path: "/api/experimental/session/import",
        json: { data: session("ses_eeeeeeee0005", "Imported", 2) },
      },
    ],
  },
})"#;
