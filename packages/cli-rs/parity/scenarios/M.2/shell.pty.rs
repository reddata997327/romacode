//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/M.2/shell.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { config, leave, opened, server, statusMask } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `!` at the start enters shell mode, Escape leaves it, Backspace at the start leaves it; Enter runs the command
// with `session.shell` and the composer returns to normal mode.


export default definePty({
  args: ["mini", "-s", "ses_mini"],
  cols: 60,
  rows: 20,
  server: server(),
  setup: (root) => config(root),
  steps: [
    opened,
    { keys: "!", settle: 300, checkpoint: "shell" },
    // Escape waits for shell mode to end: a lone ESC not yet read would join the next key.
    { keys: "\x1b", until: { gone: "Shell ·" }, settle: 300, checkpoint: "normal" },
    { keys: "!", settle: 200 },
    { keys: "\x7f", settle: 300, checkpoint: "backspace" },
    { keys: "!ls -la", settle: 300, checkpoint: "typed" },
    { keys: "\r", settle: 800, checkpoint: "ran" },
    ...leave,
  ],
  exits: true,
  masks: [statusMask],
  requests: "writes",
})"#;
