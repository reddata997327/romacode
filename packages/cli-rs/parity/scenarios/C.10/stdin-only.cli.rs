//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/stdin-only.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { server, textStep } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// With no words, stdin alone is the message.


export default defineCli({
  args: ["run"],
  stdin: "only stdin",
  server: server({ events: () => textStep("ok") }),
})"#;
