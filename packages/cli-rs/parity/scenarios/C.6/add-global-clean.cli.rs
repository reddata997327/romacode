//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.6/add-global-clean.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `mcp add --global` in a home without `~/.config/romacode`: the directory is created, as TS's
// `Global.Service` does, and the server goes into a new `romacode.json`.
export default defineCli({
  args: ["mcp", "add", "remote", "--global", "--url", "https://mcp.example.test/mcp"],
  collect: ["home/.config/romacode/romacode.json", "work/romacode.json"],
})"#;
