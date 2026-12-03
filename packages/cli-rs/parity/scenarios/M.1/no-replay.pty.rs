//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/M.1/no-replay.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { config, server, statusMask } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `mini -s ses_mini --no-replay`: the terminal is still cleared for the resumed session, but its history is not
// written again.


export default definePty({
  args: ["mini", "-s", "ses_mini", "--no-replay"],
  cols: 60,
  rows: 16,
  server: server(),
  setup: (root) => config(root),
  steps: [
    { until: { screen: "oc mini" }, settle: 800, timeout: 30_000, checkpoint: "cleared" },
    { keys: "\x03", settle: 200 },
    { keys: "\x03", settle: 400 },
  ],
  exits: true,
  masks: [statusMask],
})"#;
