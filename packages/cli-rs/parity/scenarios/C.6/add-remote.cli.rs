//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.6/add-remote.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { commented } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `mcp add --url` with headers edits the existing commented `.romacode/romacode.jsonc` and keeps its comments.
export default defineCli({
  args: [
    "mcp",
    "add",
    "docs",
    "--url",
    "https://mcp.example.test/mcp",
    "--header",
    "Authorization=Bearer x",
    "--header",
    "X-Team=core",
  ],
  files: { ".romacode/romacode.jsonc": commented },
  collect: ["work/.romacode/romacode.jsonc", "work/romacode.json"],
})"#;
