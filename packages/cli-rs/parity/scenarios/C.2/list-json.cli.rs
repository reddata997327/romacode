//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.2/list-json.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { list, location, sessions } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `session list -n 2 --format json`: the summary fields, a missing title left out.


export default defineCli({
  args: ["session", "list", "-n", "2", "--format", "json"],
  server: { routes: [location, list(sessions)] },
})"#;
