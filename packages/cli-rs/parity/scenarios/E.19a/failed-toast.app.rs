//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/E.19a/failed-toast.app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineApp, session } from "../../lib/app"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A failed execution of the open session shows the notifications plugin's error toast (F09): "Session failed" and
// the error message, without an action, since the session is already open.

const execution = (kind: string, seq: number, data: Record<string, unknown> = {}) => ({
  id: `evt_${kind}_${seq}`,
  created: seq,
  type: `session.execution.${kind}`,
  durable: { aggregateID: "ses_b", seq, version: 1 },
  data: { sessionID: "ses_b", ...data },
})

export default defineApp({
  config: { experimental: { "new-designs": true } },
  args: { sessionID: "ses_b" },
  routes: [
    { path: "/api/session/ses_b", json: { data: session("ses_b", "Fix the parser") } },
    { path: "/api/session/ses_b/message", json: { data: [], cursor: {} } },
    { path: "/api/session/ses_b/inbox", json: { data: [] } },
  ],
  steps: [
    { checkpoint: "open", until: "Fix the parser" },
    { event: execution("started", 1) },
    { event: execution("failed", 2, { error: { type: "unknown", message: "The provider returned an error." } }) },
    { checkpoint: "failed", until: "Session failed" },
  ],
})"#;
