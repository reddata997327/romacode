//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.13/prompt-new.app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineApp, session } from "../../lib/app"
//   import { catalog, inbox } from "./catalog"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `--prompt hello --session ses_new` where the server has no `ses_new` (C01): the home prompt shows the text,
// submits it once the catalogs load, and the session it creates takes the ID `ses_new`.


export default defineApp({
  args: { prompt: "hello", newSessionID: "ses_new" },
  routes: [
    ...catalog,
    { method: "POST", path: "/api/session", json: { data: session("ses_new", "") } },
    { path: "/api/session/ses_new", json: { data: session("ses_new", "") } },
    { path: "/api/session/ses_new/message", json: { data: [], cursor: {} } },
    { path: "/api/session/ses_new/inbox", json: { data: [] } },
    { method: "POST", path: "/api/session/ses_new/prompt", json: { data: inbox("ses_new") } },
  ],
  steps: [{ checkpoint: "sent", until: "Demo Model" }],
})"#;
