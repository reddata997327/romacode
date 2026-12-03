//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/E.1/epilogue.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The exit epilogue (G14): `-s ses_b` opens the session, Ctrl+C quits, and the terminal shows the wordmark, the
// session title, and the command that continues it (`util/presentation.ts`). Both sides name themselves
// "romacode" (ROMACODE_CLI_NAME).

const session = {
  id: "ses_b",
  title: "Fix the parser",
  projectID: "proj_test",
  cost: 0,
  tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
  time: { created: 1, updated: 2 },
  location: { directory: "/tmp/romacode/packages/tui" },
}

export default definePty({
  args: ["-s", "ses_b"],
  cols: 100,
  rows: 30,
  server: {
    fallback: "tui",
    routes: [
      { path: "/api/session/ses_b", json: { data: session } },
      { path: "/api/session/ses_b/message", json: { data: [], cursor: {} } },
      { path: "/api/session/ses_b/inbox", json: { data: [] } },
    ],
  },
  steps: [
    { until: { screen: "Fix the parser" }, settle: 500, timeout: 30_000 },
    // One Ctrl+C on the empty prompt exits; a second press could land once the terminal is restored, as a SIGINT.
    { keys: "\x03", until: { screen: "romacode -s ses_b" }, settle: 300, checkpoint: "epilogue", timeout: 10_000 },
  ],
  osc: [],
  exits: true,
})"#;
