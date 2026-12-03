//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.6/add-local.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `mcp add` with a command after `--` writes a local server into a new `romacode.json`.
export default defineCli({
  args: [
    "mcp",
    "add",
    "files",
    "--env",
    "ROOT=/srv",
    "--env",
    "MODE=ro",
    "--",
    "npx",
    "-y",
    "@acme/files",
    "--root",
    ".",
  ],
  collect: ["work/romacode.json"],
})"#;
