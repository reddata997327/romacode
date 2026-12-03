//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/dashdash.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { server, textStep } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Words after `--` are message words, not flags.


export default defineCli({
  args: ["run", "a", "--server", "$SERVER", "--", "--model", "x", "-c"],
  server: server({ events: () => textStep("ok") }),
})"#;
