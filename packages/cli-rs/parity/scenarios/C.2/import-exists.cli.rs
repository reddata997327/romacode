//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.2/import-exists.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { importFile, location } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A 409 from the import: "Session already exists" on stderr, exit 0.


export default defineCli({
  args: ["session", "import", importFile],
  server: {
    routes: [
      location,
      { method: "POST", path: "/api/experimental/session/import", status: 409, json: { _tag: "Conflict" } },
    ],
  },
})"#;
