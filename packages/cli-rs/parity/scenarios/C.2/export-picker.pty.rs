//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.2/export-picker.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { exportRoute, list, location, sessions } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `session export` without an ID on a terminal: the picker (on stderr) lists the sessions with their
// time and short ID, typing filters, Enter exports the focused one.


export default definePty({
  args: ["session", "export"],
  cols: 90,
  rows: 30,
  server: { routes: [location, list(sessions), exportRoute()] },
  steps: [
    { until: { screen: "Select session to export" }, settle: 300, checkpoint: "picker", timeout: 30_000 },
    { keys: "\x1b[B", settle: 250, checkpoint: "moved" },
    { keys: "parser", settle: 250, checkpoint: "filtered" },
    { keys: "\r", until: { screen: "messages" }, settle: 300, checkpoint: "exported" },
  ],
  osc: [],
  exits: true,
  requests: true,
})"#;
