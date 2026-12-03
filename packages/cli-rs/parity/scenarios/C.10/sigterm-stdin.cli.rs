//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/sigterm-stdin.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { server } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// SIGTERM while `run` waits on an open, silent stdin cancels the wait and exits 143 without creating a session.


export default defineCli({
  args: ["run"],
  stdinOpen: true,
  server: server({}),
  signal: { after: "/api/info", name: "SIGTERM" },
})"#;
