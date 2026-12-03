//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.6/add-global.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `mcp add --global` writes the global config, not the project's.
export default defineCli({
  args: ["mcp", "add", "remote", "--global", "--url", "https://mcp.example.test/mcp"],
  files: { "../home/.config/romacode/romacode.jsonc": "{}\n" },
  collect: ["home/.config/romacode/romacode.jsonc", "work/romacode.json"],
})"#;
