//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/OT/text-sizing-tui.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { home, homeMasks } from "./home"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The TUI starts under a shell's output in a terminal that draws OSC 66 as kitty does. After exit the shell rows come
// back whole: no text sizing probe overwrites them (RomaTui #2056, on both sides since 0.9.4).


export default definePty({
  args: [],
  cols: 100,
  rows: 30,
  ...home,
  preface: "$ ls\r\nalpha  beta  gamma\r\n$ romacode\r\n",
  terminal: "kitty",
  steps: [
    { until: { screen: "█▀▀█" }, settle: 500, timeout: 30_000, checkpoint: "home" },
    // One Ctrl+C on the empty prompt exits; a second press could land once the terminal is restored, as a SIGINT.
    { keys: "\x03", until: { exit: true }, settle: 800, checkpoint: "exit" },
  ],
  exits: true,
  masks: homeMasks,
})"#;
