//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/fork.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { server, session, textStep } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `-s ses_old --fork --archived --format json`: the session is forked, and the fork archived.


export default defineCli({
  args: ["run", "-s", "ses_old", "--fork", "--archived", "--format", "json", "again"],
  server: server({
    sessionID: "ses_fork",
    events: () => textStep("ok"),
    routes: [
      {
        path: "/api/session/ses_old",
        json: { data: session("ses_old", { agent: "build", model: { providerID: "demo", id: "model" } }) },
      },
      {
        method: "POST",
        path: "/api/session/ses_old/fork",
        json: { data: session("ses_fork", { agent: "build", model: { providerID: "demo", id: "model" } }) },
      },
      { method: "POST", path: "/api/session/ses_fork/agent", status: 204 },
      { method: "POST", path: "/api/session/ses_fork/model", status: 204 },
      { method: "PATCH", path: "/api/session/ses_fork", status: 204 },
    ],
  }),
})"#;
