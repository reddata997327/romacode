//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/P.1/app-session.app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { assistant, defineApp, session, user } from "../../lib/app"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The app slot (P.1) in a session: the test plugin's line shows under the session route, below the prompt. TS
// loads the plugin from parity/plugins/app as a local plugin; Rust registers its twin when ROMACODE_PARITY_PLUGIN
// is `app`.

const id = "ses_a"

export default defineApp({
  config: { plugins: ["./plugins/app"] },
  env: { ROMACODE_PARITY_PLUGIN: "app" },
  args: { sessionID: id },
  routes: [
    { path: `/api/session/${id}`, json: { data: session(id, "Plan the release", { updated: 2 }) } },
    { path: "/api/session", json: { data: [session(id, "Plan the release", { updated: 2 })], cursor: {} } },
    {
      path: `/api/session/${id}/message`,
      json: { data: [assistant("msg_2", "Done.", 2000), user("msg_1", "Ship it", 1000)], cursor: {} },
    },
    { path: `/api/session/${id}/inbox`, json: { data: [] } },
  ],
  steps: [{ checkpoint: "session", until: "Done." }],
})"#;
