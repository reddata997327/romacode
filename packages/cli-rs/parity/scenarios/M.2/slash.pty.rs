//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/M.2/slash.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { config, leave, opened, server, statusMask } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `/` lists mini's built-ins and the server's commands; a query filters them; Escape removes the typed trigger;
// Enter on a command sends it with `session.command`; `/compact` cannot be queued.


export default definePty({
  args: ["mini", "-s", "ses_mini"],
  cols: 60,
  rows: 20,
  server: server(),
  setup: (root) => config(root),
  steps: [
    opened,
    { keys: "/", settle: 400, checkpoint: "slash" },
    { keys: "\x1b[B\x1b[B", settle: 300, checkpoint: "moved" },
    { keys: "re", settle: 400, checkpoint: "filtered" },
    // Escape waits for the list to close: a lone ESC not yet read would join the next key.
    { keys: "\x1b", until: { gone: "Review the working tree" }, settle: 300, checkpoint: "hidden" },
    { keys: "/rev", settle: 300 },
    { keys: "\r", settle: 800, checkpoint: "sent" },
    { keys: "/compact ", settle: 300 },
    { keys: "\x18\r", settle: 300, checkpoint: "not-queued" },
    // The first Ctrl+C clears the draft.
    { keys: "\x03", settle: 200 },
    ...leave,
  ],
  exits: true,
  masks: [statusMask],
  requests: "writes",
})"#;
