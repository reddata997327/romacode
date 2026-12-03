//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/OT/split-paste.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { home, homeMasks } from "./home"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A bracketed paste whose start marker arrives in two reads, 300 ms apart. The client waits for the rest of the
// marker and inserts the paste whole, on two rows, so the prompt grows by one (RomaTui #2046, on both sides since
// 0.9.4).


export default definePty({
  args: [],
  cols: 100,
  rows: 30,
  ...home,
  steps: [
    { until: { screen: "█▀▀█" }, settle: 500, timeout: 30_000 },
    { keys: "hi ", until: { screen: "hi" }, settle: 200, checkpoint: "typed" },
    { keys: "\x1b[20", settle: 300 },
    { keys: "0~one\rtwo\x1b[201~", settle: 800, checkpoint: "pasted" },
  ],
  masks: homeMasks,
})"#;
