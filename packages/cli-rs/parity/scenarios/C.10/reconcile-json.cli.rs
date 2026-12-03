//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/reconcile-json.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { assistant, server } from "./fixture"
//   import { content } from "./reconcile.cli"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// As `reconcile`, in JSON: step_start, text, tool_use and step_finish built from the projected message.



export default defineCli({
  args: ["run", "--format", "json", "--thinking", "hello"],
  server: server({ messages: [assistant(content, { snapshot: { start: "s1", end: "s2" } })] }),
})"#;
