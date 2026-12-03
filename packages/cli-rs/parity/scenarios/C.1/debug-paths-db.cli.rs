//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.1/debug-paths-db.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `debug paths db` with a relative `ROMACODE_DB`, which resolves against the data directory.

export default defineCli({
  args: ["debug", "paths", "db"],
  env: { ROMACODE_DB: "../custom/./my.db" },
})"#;
