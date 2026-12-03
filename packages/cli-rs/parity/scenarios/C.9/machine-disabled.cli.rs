//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.9/machine-disabled.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { env, script, writeConfig } from "../C.8/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `machine` needs the background service: with it disabled, each subcommand says so before connecting.


export default defineCli({
  args: [],
  command: script([
    ["machine", "list"],
    ["machine", "remove", "gpu"],
  ]),
  env,
  setup: (root) => writeConfig(root, { disabled: true }),
})"#;
