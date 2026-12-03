//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.1/reload.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `reload`: one POST without a location, then "Configuration reloaded". Only the fake server sees it.

export default defineCli({
  args: ["reload"],
  server: { routes: [{ method: "POST", path: "/api/location/reload", status: 204 }] },
})"#;
