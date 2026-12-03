//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.2/export-empty.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { exportRoute, list, location } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The export picker with no sessions: "No sessions found", "Done", exit 0.


export default definePty({
  args: ["session", "export"],
  cols: 90,
  rows: 20,
  server: { routes: [location, list([]), exportRoute()] },
  steps: [{ until: { screen: "Done" }, settle: 300, checkpoint: "empty", timeout: 30_000 }],
  osc: [],
  exits: true,
  requests: true,
})"#;
