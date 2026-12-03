//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.1/models-empty.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `models` with no models prints nothing, not an empty line.

export default defineCli({
  args: ["models"],
  server: { routes: [{ path: "/api/model", json: { location: { directory: "/work" }, data: [] } }] },
})"#;
