//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/E.5/leader-timeout.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The leader sequence expires `leader.timeout` (2,000 ms by default) after the leader key (`keymap.tsx:137-146`).
// One second after Ctrl+X, `l` still completes `session.list` (<leader>l); past the timeout, `l` is typed into the
// prompt. `settle` waits at least that long, so the first wait stays under the timeout and the second goes past it.

const config = JSON.stringify({ experimental: { "new-designs": true }, debug: { devtools: false } })

export default definePty({
  args: [],
  cols: 100,
  rows: 30,
  env: { ROMACODE_CLI_CONFIG_CONTENT: config },
  server: { fallback: "tui" },
  steps: [
    { until: { screen: "█▀▀█" }, settle: 500, timeout: 30_000 },
    { keys: "\x18", settle: 1000 },
    { keys: "l", until: { screen: "Search sessions" }, settle: 300, checkpoint: "completed" },
    // Escape waits for the list to close: a lone ESC not yet read would join the leader key.
    { keys: "\x1b", until: { gone: "Search sessions" }, settle: 300 },
    { keys: "\x18", settle: 2600 },
    { keys: "l", settle: 300, absent: "Search sessions", checkpoint: "expired" },
  ],
  osc: [],
  masks: [
    { pattern: /Ask anything… .*$/, reason: "the placeholder example: random in TS and Rust" },
    {
      pattern: /(<root>|\/)\S*(\s+shift\+tab agents.*)?$/,
      reason:
        "the prompt footer: the location (the server's default in TS, the launch directory in Rust) and E.14's hints",
    },
  ],
})"#;
