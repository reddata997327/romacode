//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/M.1/resize.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { config, plain, server, statusMask } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A resize replays the transcript at the new width: the terminal is cleared, the messages are listed again, and the
// header and the wrapped rows follow the new width. The history is plain text (prompts and errors).


export default definePty({
  args: ["mini", "-s", "ses_mini"],
  cols: 60,
  rows: 16,
  server: server({ messages: plain }),
  setup: (root) => config(root),
  steps: [
    { until: { screen: "Rate limited" }, settle: 600, timeout: 30_000 },
    { resize: { cols: 24, rows: 16 }, settle: 1500, checkpoint: "narrow", scrollback: 24 },
    { keys: "\x03", settle: 200 },
    { keys: "\x03", settle: 400 },
  ],
  exits: true,
  masks: [statusMask],
})"#;
