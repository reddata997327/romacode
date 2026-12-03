//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.2/export.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { exportRoute } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `session export <id> --sanitize`: the transfer data, pretty-printed.


export default defineCli({
  args: ["session", "export", "ses_aaaaaaaa0001", "--sanitize"],
  server: { routes: [exportRoute()] },
})"#;
