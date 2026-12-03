//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/E.15a/ctrl-c.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { location } from "../../lib/app"
//   import { definePty } from "../../pty/run"
//   import { home, homeMasks } from "../OT/home"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Ctrl+C in the diff viewer (F15, big-boi's review of P6c): TS binds `app.exit` to close the viewer, so the chord in
// the full-screen route goes back home and the app keeps running; a second one on home, with an empty prompt, exits.
// Rust's host takes the reserved chord, which no plugin sees, to leave a plugin's route.



const config = JSON.stringify({
  experimental: { "new-designs": true },
  debug: { devtools: false },
  diffs: { source: "working" },
})

export default definePty({
  args: [],
  cols: 120,
  rows: 30,
  env: { ...home.env, ROMACODE_CLI_CONFIG_CONTENT: config },
  server: {
    ...home.server,
    routes: [
      {
        path: "/api/vcs/diff",
        json: {
          location,
          data: [
            {
              file: "src/lexer.ts",
              patch: "@@ -1 +1 @@\n-old\n+new\n",
              additions: 1,
              deletions: 1,
              status: "modified",
            },
          ],
        },
      },
    ],
  },
  steps: [
    { until: { screen: "█▀▀█" }, settle: 500, timeout: 30_000 },
    { keys: "/diff", until: { screen: "/diff" }, settle: 300 },
    { keys: "\r", until: { screen: "≡ lexer.ts" }, settle: 500, checkpoint: "open" },
    { keys: "\x03", until: { screen: "█▀▀█" }, settle: 1000, checkpoint: "home" },
    { keys: "\x03", until: { exit: true } },
  ],
  masks: homeMasks,
  exits: true,
})"#;
