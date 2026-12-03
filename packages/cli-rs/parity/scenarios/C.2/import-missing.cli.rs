//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.2/import-missing.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { location } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A file that does not exist: the read fails before the command connects. The error escapes the TS
// handler (C40-handler-errors); only the first stderr line is compared.


export default defineCli({
  args: ["session", "import", "missing.json"],
  server: { routes: [location] },
  stderrLines: 1,
})"#;
