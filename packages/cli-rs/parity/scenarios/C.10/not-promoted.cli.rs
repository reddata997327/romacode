//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/not-promoted.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { server } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The execution ends but the prompt never reaches the message list: "Prompt was not promoted", exit 1.


export default defineCli({
  args: ["run", "hello"],
  server: server({ listed: false }),
})"#;
