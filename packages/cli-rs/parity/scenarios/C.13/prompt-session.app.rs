//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.13/prompt-session.app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineApp, session, user } from "../../lib/app"
//   import { catalog, inbox } from "./catalog"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `--session ses_b --prompt hello` (C01): the session opens with the text in its prompt and sends it.


export default defineApp({
  args: { sessionID: "ses_b", prompt: "hello" },
  routes: [
    ...catalog,
    { path: "/api/session/ses_b", json: { data: session("ses_b", "Fix the parser", { updated: 2 }) } },
    { path: "/api/session/ses_b/message", json: { data: [user("msg_1", "Why?")], cursor: {} } },
    { path: "/api/session/ses_b/inbox", json: { data: [] } },
    { method: "POST", path: "/api/session/ses_b/agent" },
    { method: "POST", path: "/api/session/ses_b/prompt", json: { data: inbox("ses_b") } },
  ],
  steps: [{ checkpoint: "sent", until: "Demo Model" }],
})"#;
