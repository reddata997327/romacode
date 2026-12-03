//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/M.3/palette-caret.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { config, leave, opened, server } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Closing the command palette keeps the draft's caret where it was: a key typed after Escape lands mid-draft,
// not at the end.


export default definePty({
  args: ["mini", "-s", "ses_mini"],
  cols: 80,
  rows: 30,
  server: server(),
  setup: (root) => config(root),
  steps: [
    { ...opened, until: { screen: "ctrl+p menu" } },
    { keys: "hello world", until: { screen: "hello world" }, settle: 200 },
    { keys: "\x1b[D\x1b[D\x1b[D\x1b[D\x1b[D", settle: 200 },
    { keys: "\x10", until: { screen: "Commands" }, settle: 400 },
    { keys: "\x1b", until: { screen: "ctrl+p menu" }, settle: 400 },
    { keys: "X", until: { screen: "hello Xworld" }, settle: 300, checkpoint: "typed" },
    ...leave,
  ],
  exits: true,
  requests: "writes",
})"#;
