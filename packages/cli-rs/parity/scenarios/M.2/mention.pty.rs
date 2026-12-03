//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/M.2/mention.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { config, leave, opened, server, statusMask } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `@` lists subagents, then the file search's results; Tab picks one as a mention part, and Enter sends it in the
// prompt's `agents` and `files`.


export default definePty({
  args: ["mini", "-s", "ses_mini"],
  cols: 60,
  rows: 20,
  server: server(),
  setup: (root) => config(root),
  steps: [
    opened,
    { keys: "ask @gen", settle: 600, checkpoint: "listed" },
    { keys: "\t", settle: 300, checkpoint: "agent" },
    { keys: "and @main", settle: 600, checkpoint: "file" },
    { keys: "\r", settle: 300, checkpoint: "picked" },
    { keys: "\x7f\x7f", settle: 300, checkpoint: "atomic" },
    { keys: "@main", settle: 600 },
    { keys: "\r", settle: 300 },
    { keys: "\r", settle: 1000, checkpoint: "sent" },
    ...leave,
  ],
  exits: true,
  masks: [statusMask],
  requests: "writes",
})"#;
