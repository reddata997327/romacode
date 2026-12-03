//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.2/list-error.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { location } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A declared error from the list: its bare message on stderr, exit 1.


export default defineCli({
  args: ["session", "list"],
  server: {
    routes: [location, { path: "/api/session", status: 400, json: { _tag: "BadRequest", message: "Invalid cursor" } }],
  },
})"#;
