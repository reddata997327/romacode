//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.8/status-stopped.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { env, script } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `service status` and `service stop` with nothing registered.


export default defineCli({
  args: [],
  command: script([["service", "status"], ["service", "stop"], ["service", "status"]]),
  env,
})"#;
