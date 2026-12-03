//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/M.2/queue.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { event, leave, opened, server } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// While a turn runs, Enter steers the next prompt into the inbox and `prompt.queue` (Ctrl+X Enter) queues one;
// an empty Enter steers the queued one; a shell command cannot be queued; Ctrl+L clears the screen.


export default definePty({
  args: ["mini", "-s", "ses_mini"],
  cols: 60,
  rows: 20,
  server: server({
    wait: 6000,
    // The first prompt starts a turn that stays open while `session.wait` holds.
    events: (id, requests) =>
      requests.filter((entry) => entry.path.endsWith("/prompt")).length === 1
        ? [event("session.inbox.delivered", { inboxID: id }), event("session.execution.started", {})]
        : [],
  }),
  // A still spinner, so the screen settles while the turn runs.
  setup: async (root) => {
    await Bun.write(
      `${root}/home/.config/romacode/cli.json`,
      JSON.stringify({ animations: false, mini: { splash: "hide" } }),
    )
  },
  steps: [
    opened,
    { keys: "first", settle: 200 },
    { keys: "\r", settle: 600, checkpoint: "running" },
    { keys: "steer this", settle: 200 },
    { keys: "\r", settle: 600 },
    { keys: "queue this", settle: 200 },
    { keys: "\x18\r", settle: 600, checkpoint: "queued" },
    // Enter on an empty composer steers the first queued prompt.
    { keys: "\r", settle: 600 },
    { keys: "!", settle: 100 },
    { keys: "ls", settle: 100 },
    { keys: "\x18\r", settle: 400, checkpoint: "refused" },
    // Escape shows no text to wait for, so it goes as the Kitty keyboard sends it (Mini turned it on): a lone ESC the
    // program had not yet timed out would join Ctrl+L.
    { keys: "\x1b[27u", settle: 100 },
    { keys: "\x0c", settle: 600, checkpoint: "cleared" },
    // The first Ctrl+C clears the draft.
    { keys: "\x03", settle: 200 },
    ...leave,
  ],
  exits: true,

  requests: "writes",
})"#;
