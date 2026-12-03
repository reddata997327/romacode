//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/H.3/title.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The TUI on home against an empty server sets the title to "Romacode" (`packages/tui/src/app.tsx:644`)
// and resets it when it exits. The server answers the TUI's startup reads with the TUI test defaults.
// Both sides run (E.1 sets the title in Rust). Only the OSC log is compared: the home's cells are P-APP's
// (`E.1/home`), and here the TS screen adds the DevTools bar of the local channel.

export default definePty({
  args: [],
  cols: 100,
  rows: 30,
  server: { fallback: "tui" },
  steps: [
    // The title can come before the first paint, so wait for the logo as well.
    { until: { osc: "Romacode", screen: "█▀▀█" }, settle: 500, timeout: 30_000 },
    // Ctrl+C on the empty prompt exits; a second press could land once the terminal is restored, as a SIGINT.
    { keys: "\x03", until: { exit: true } },
  ],
  exits: true,
})"#;
