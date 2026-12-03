//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.2/export-cancel.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { exportRoute, list, location, sessions } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Escape in the export picker: "Cancelled", exit 130, and no export request.


export default definePty({
  args: ["session", "export"],
  cols: 90,
  rows: 20,
  server: { routes: [location, list(sessions), exportRoute()] },
  steps: [
    { until: { screen: "Select session to export" }, settle: 300, timeout: 30_000 },
    { keys: "\x1b", until: { screen: "Cancelled" }, settle: 300, checkpoint: "cancelled" },
  ],
  osc: [],
  exits: true,
  requests: true,
})"#;
