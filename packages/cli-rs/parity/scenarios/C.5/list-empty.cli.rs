//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.5/list-empty.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { integrationRoutes, integrations, sink } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `auth list` when nothing is connected.
export default defineCli({
  args: ["auth", "list"],
  env: sink,
  server: { routes: [...integrationRoutes(integrations.map((item) => ({ ...item, connections: [] })))] },
})"#;
