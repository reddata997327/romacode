//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.4/bad-header.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A header without `name:` fails before the request. First stderr line only (C40-handler-errors).

export default defineCli({
  args: ["api", "get", "/api/session", "-H", ":value"],
  server: { routes: [] },
  stderrLines: 1,
})"#;
