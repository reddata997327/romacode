//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/P.0b/foreground-twice.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { home, install, leave } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Two programs asked for in one call: the terminal goes to the first, and the second is
// refused at once with its own reply, instead of replacing the first unseen. Rust only.


export default definePty({
  args: [],
  cols: 100,
  rows: 30,
  server: { fallback: "tui" },
  setup: (root) => install(root),
  steps: [
    ...home,
    { keys: "/p0btwice echo ready-$((1+1)); sleep 1", settle: 300 },
    { keys: "\r", until: { screen: "ready-2" }, timeout: 15_000 },
    // The sample sets each reply as the title too, so the title log has both.
    { until: { osc: "p0b error another program is in the foreground" } },
    { until: { osc: 'p0b exit {"code":0}' }, settle: 300 },
    ...leave,
  ],
  osc: ["title"],
  exits: true,
  rsOnly: true,
})"#;
