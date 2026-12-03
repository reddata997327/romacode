//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.8/start-running.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { env, info, only, register } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `service start` with a ready service registered: it is reused, and its URL printed.


export default defineCli({
  args: [],
  command: only(["service", "start"]),
  env,
  server: { version: false, routes: [info([])] },
  setup: register,
})"#;
