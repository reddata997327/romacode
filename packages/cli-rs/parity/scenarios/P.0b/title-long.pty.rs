//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/P.0b/title-long.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { home, install, leave } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A plugin's title longer than the 4091 bytes OpenTUI takes: the TUI sends it cut on a
// character boundary and keeps running, instead of failing its terminal session and exiting. Rust only.


export default definePty({
  args: [],
  cols: 100,
  rows: 30,
  server: { fallback: "tui" },
  setup: (root) => install(root),
  steps: [
    ...home,
    { keys: "/p0blong", until: { screen: "Set a long title" }, settle: 300 },
    { keys: "\r", until: { osc: "p0b long éé" }, settle: 300 },
    { keys: "still here", until: { screen: "still here" }, settle: 300 },
    { keys: "\x15", until: { gone: "still here" }, settle: 200 },
    ...leave,
  ],
  osc: ["title"],
  exits: true,
  rsOnly: true,
})"#;
