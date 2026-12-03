//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.6/add-replace.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { commented } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `mcp add` over an existing name replaces that server in place.
export default defineCli({
  args: ["mcp", "add", "existing", "--url", "https://mcp.example.test/"],
  files: { "romacode.json": commented },
  collect: ["work/romacode.json"],
})"#;
