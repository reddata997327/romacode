//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.4/openapi-error.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The document fails to load. The message differs on purpose (C40-handler-errors); only the exit and the
// requests are compared.

export default defineCli({
  args: ["api", "session.list"],
  server: { routes: [{ path: "/openapi.json", status: 500, json: { message: "no" } }] },
  stderrLines: 0,
})"#;
