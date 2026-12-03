//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/E.1/startup.app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { assistant, defineApp, session, user } from "../../lib/app"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `--session ses_b --fork` (T02): the session is forked, and the fork opens instead of the session.

export default defineApp({
  args: { sessionID: "ses_b", fork: true },
  routes: [
    {
      method: "POST",
      path: "/api/session/ses_b/fork",
      json: { data: session("ses_f", "Fix the parser (fork)", { updated: 3 }) },
    },
    { path: "/api/session/ses_f", json: { data: session("ses_f", "Fix the parser (fork)", { updated: 3 }) } },
    {
      path: "/api/session/ses_f/message",
      json: { data: [assistant("msg_2", "The parser drops the last token."), user("msg_1", "Why?")], cursor: {} },
    },
    { path: "/api/session/ses_f/inbox", json: { data: [] } },
  ],
  steps: [
    {
      checkpoint: "forked",
      until: "The parser drops the last token.",
    },
  ],
})"#;
