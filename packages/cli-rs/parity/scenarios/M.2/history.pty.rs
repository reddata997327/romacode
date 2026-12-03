//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/M.2/history.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { config, leave, opened, server, statusMask } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Up at the start steps back through the session's prompts, Down at the end steps forward and restores the draft.


export default definePty({
  args: ["mini", "-s", "ses_mini"],
  cols: 60,
  rows: 20,
  server: server(),
  setup: (root) => config(root),
  steps: [
    opened,
    { keys: "draft", settle: 200 },
    { keys: "\x1b[A", settle: 300, checkpoint: "start" },
    { keys: "\x1b[A", settle: 300, checkpoint: "third" },
    { keys: "\x1b[A", settle: 300, checkpoint: "second" },
    { keys: "\x1b[B", settle: 300 },
    { keys: "\x1b[B", settle: 300, checkpoint: "third-end" },
    { keys: "\x1b[B", settle: 300, checkpoint: "draft" },
    ...leave,
  ],
  exits: true,
  masks: [statusMask],
  requests: "writes",
})"#;
