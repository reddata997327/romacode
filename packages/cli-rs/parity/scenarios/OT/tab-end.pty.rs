//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/OT/tab-end.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { home, homeMasks, paste } from "./home"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// gh-triage-2012: a tab is two cells in the editor. On `ab\tcd`, Left then Down moves the cursor to the end of the
// text, so `X` goes after `d`. A client that measures the end with its own width count stops before `d`.


export default definePty({
  args: [],
  cols: 100,
  rows: 30,
  ...home,
  steps: [
    { until: { screen: "█▀▀█" }, settle: 500, timeout: 30_000 },
    { keys: paste("ab\tcd"), settle: 500, checkpoint: "pasted" },
    { keys: "\x1b[D", settle: 300 },
    { keys: "\x1b[B", settle: 300 },
    { keys: "X", settle: 500, checkpoint: "typed" },
  ],
  masks: homeMasks,
})"#;
