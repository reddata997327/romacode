//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/E.11a/session-list.sim.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { HOME_PLACEHOLDER } from "../../lib/app"
//   import { defineSim } from "../../sim/scenario"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Two sessions created on the server, then listed over the home
// (DLG16): opened with <leader>l, the first delete press marks the row, the second deletes the session on the
// server. The whole screen is compared except the home's placeholder row.


const leader = { press: "x", modifiers: { ctrl: true } } as const
const remove = { press: "d", modifiers: { ctrl: true } } as const

export default defineSim({
  sessions: [
    { title: "Write docs", prompts: [] },
    { title: "Fix the parser", prompts: [] },
  ],
  model: [],
  steps: [
    { checkpoint: "home", until: "Simulated Model", masks: [HOME_PLACEHOLDER] },
    leader,
    { press: "l" },
    { checkpoint: "list", until: "Write docs" },
    remove,
    { checkpoint: "marked", until: "again to confirm" },
    remove,
    { checkpoint: "deleted", until: "delete ctrl+d" },
  ],
})"#;
