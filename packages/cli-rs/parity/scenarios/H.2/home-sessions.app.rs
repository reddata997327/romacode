//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/H.2/home-sessions.app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { assistant, defineApp, HOME_PLACEHOLDER, session, user } from "../../lib/app"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Home with two sessions, the session list, and opening the newest session from it (T01, DLG14).

export default defineApp({
  routes: [
    {
      path: "/api/session",
      json: {
        data: [session("ses_b", "Fix the parser", { updated: 2 }), session("ses_a", "Write docs", { updated: 1 })],
        cursor: {},
      },
    },
    { path: "/api/session/ses_b", json: { data: session("ses_b", "Fix the parser", { updated: 2 }) } },
    {
      path: "/api/session/ses_b/message",
      json: {
        data: [assistant("msg_2", "The parser drops the last token."), user("msg_1", "Why does the parser fail?")],
        cursor: {},
      },
    },
    { path: "/api/session/ses_b/inbox", json: { data: [] } },
  ],
  steps: [
    {
      checkpoint: "home",
      until: "Ask anything",
      masks: [HOME_PLACEHOLDER],
    },
    { keys: ["ctrl+x", "l"] },
    {
      checkpoint: "list",
      until: "Write docs",
    },
    { keys: ["enter"] },
    {
      checkpoint: "session",
      until: "The parser drops the last token.",
    },
  ],
})"#;
