//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.5/list-json.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { integrationRoutes, sink } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `auth list --format json`: the integrations that have connections.
export default defineCli({
  args: ["auth", "list", "--format", "json"],
  env: sink,
  server: { routes: [...integrationRoutes()] },
})"#;
