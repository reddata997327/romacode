//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/continue.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { server, session, textStep } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `-c -m demo/other#high --agent plan --title kept --archived`: the latest session of the directory is
// resumed, so neither the title nor the archive flag is applied; the agent and model are switched.


export default defineCli({
  args: ["run", "-c", "-m", "demo/other#high", "--agent", "plan", "--title", "kept", "--archived", "again"],
  server: server({
    sessionID: "ses_old",
    events: () => textStep("ok"),
    routes: [
      {
        path: "/api/session",
        json: {
          data: [
            session("ses_child", { location: { directory: "/tmp/run/sub" } }),
            session("ses_old", { agent: "build" }),
          ],
          cursor: {},
        },
      },
      { method: "POST", path: "/api/session/ses_old/agent", status: 204 },
      { method: "POST", path: "/api/session/ses_old/model", status: 204 },
    ],
  }),
})"#;
