//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.9/pair-url.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { env, info, only, pairRoute, register } from "../C.8/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `pair --url`: the given external URL replaces the server's, and there is no SSH hint.


export default defineCli({
  args: [],
  command: only(["pair", "--url", "https://romacode.example/base/"]),
  env,
  server: { version: false, routes: [info(["http://127.0.0.1:4096"]), pairRoute] },
  setup: register,
})"#;
