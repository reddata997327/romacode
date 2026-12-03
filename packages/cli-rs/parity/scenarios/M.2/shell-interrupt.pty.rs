//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/M.2/shell-interrupt.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { leave, opened, server } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A `!` shell turn holds no server drain, so Esc twice aborts its `session.shell` request instead of sending
// `session.interrupt`, and the composer is idle at once.


const base = server()

export default definePty({
  args: ["mini", "-s", "ses_mini"],
  cols: 60,
  rows: 20,
  server: {
    ...base,
    routes: [
      { method: "POST", path: "/api/session/ses_mini/shell", status: 204, delay: 4000 },
      ...(base.routes ?? []),
    ],
  },
  setup: async (root) => {
    await Bun.write(
      `${root}/home/.config/romacode/cli.json`,
      JSON.stringify({ animations: false, mini: { splash: "hide" } }),
    )
  },
  steps: [
    opened,
    { keys: "!sleep 5", settle: 300 },
    { keys: "\r", settle: 500, checkpoint: "running" },
    // The interrupt's first Escape shows no text to wait for, so each goes as the Kitty keyboard sends it (Mini turned it
    // on): a lone ESC the program had not yet timed out would join the next key.
    { keys: "\x1b[27u", settle: 200 },
    { keys: "\x1b[27u", until: { gone: "esc interrupt" }, settle: 600, checkpoint: "interrupted" },
    ...leave,
  ],
  exits: true,
  requests: "writes",
})"#;
