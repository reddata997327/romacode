//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/M.1/ttfd.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { config, server, statusMask } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `ROMACODE_SHOW_TTFD=1` on a new session: the time to the first frame is the first row of the transcript.


export default definePty({
  args: ["mini"],
  cols: 60,
  rows: 10,
  env: { ROMACODE_SHOW_TTFD: "1" },
  server: server(),
  setup: (root) => config(root),
  steps: [
    { until: { screen: /startup \d+ms/ }, settle: 600, timeout: 30_000, checkpoint: "startup" },
    { keys: "\x03", settle: 200 },
    { keys: "\x03", settle: 400 },
  ],
  exits: true,
  masks: [statusMask, { pattern: /startup \d+ms/, reason: "the time differs per run" }],
})"#;
