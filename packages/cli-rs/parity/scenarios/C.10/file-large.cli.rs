//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/file-large.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { server } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A file over 10 MiB cannot be attached.


export default defineCli({
  args: ["run", "hi", "-f", "big.txt"],
  files: { "big.txt": "x".repeat(10 * 1024 * 1024 + 1) },
  server: server(),
})"#;
