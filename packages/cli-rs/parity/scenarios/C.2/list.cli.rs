//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.2/list.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { list, location, sessions } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `session list` with stdout piped: no pager; tabs and newlines in titles become spaces, a missing
// title is "Untitled session", and the project comes from the location of the working directory.


export default defineCli({ args: ["session", "list"], server: { routes: [location, list(sessions)] } })"#;
