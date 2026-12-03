//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/E.10a/export-location.app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { assistant, defineApp, session, user } from "../../lib/app"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The export options' Location row (DLG31, #62490): under Format, `project` by default; Down selects it and Space
// switches it to `temp`, which stays when Right turns the format to JSON. Escape closes without saving: the saved
// path depends on the machine's temporary directory and wraps in the result dialog, so
// crates/tui/tests/all/actions.rs checks where the file goes.

const id = "ses_x"

export default defineApp({
  height: 30,
  config: { experimental: { "new-designs": true } },
  args: { sessionID: id },
  routes: [
    { path: `/api/session/${id}`, json: { data: session(id, "Fix the parser", { updated: 2 }) } },
    {
      path: `/api/session/${id}/message`,
      json: { data: [assistant("msg_2", "Fixed it.", 2000), user("msg_1", "Read the parser", 1000)], cursor: {} },
    },
    { path: `/api/session/${id}/inbox`, json: { data: [] } },
  ],
  steps: [
    { checkpoint: "session", until: "Fixed it." },
    { keys: ["ctrl+x", "x"] },
    { checkpoint: "options", until: "Export session" },
    { keys: ["down"] },
    { checkpoint: "location", until: "‹ project ›" },
    { keys: ["space"] },
    { checkpoint: "temp", until: "‹ temp ›" },
    { keys: ["up", "right"] },
    { checkpoint: "json", until: "Sanitize" },
    { keys: ["escape"] },
    { checkpoint: "closed" },
  ],
})"#;
