//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/OT/line-end.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { home, homeMasks } from "./home"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The command palette's search field holds more text than it shows. After Ctrl+A, `input.visual.line.end` (Alt+E)
// moves to the end of the text, so `X` goes there (RomaTui #2053, on both sides since 0.9.4).


export default definePty({
  args: [],
  cols: 100,
  rows: 30,
  ...home,
  steps: [
    { until: { screen: "█▀▀█" }, settle: 500, timeout: 30_000 },
    { keys: "\x10", until: { screen: "Search commands" }, settle: 500 },
    { keys: "abcdefghij".repeat(9), settle: 500, checkpoint: "typed" },
    { keys: "\x01", settle: 300, checkpoint: "start" },
    { keys: "\x1be", settle: 300 },
    { keys: "X", settle: 500, checkpoint: "end" },
  ],
  masks: homeMasks,
})"#;
