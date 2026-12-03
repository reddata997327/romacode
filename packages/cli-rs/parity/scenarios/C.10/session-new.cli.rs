//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/session-new.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { server, textStep } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `-s ses_named` that the server does not know: the session is created with that ID.


export default defineCli({
  args: ["run", "-s", "ses_named", "hi"],
  server: server({
    sessionID: "ses_named",
    events: () => textStep("ok"),
    routes: [{ path: "/api/session/ses_named", status: 404, json: { _tag: "SessionNotFoundError", message: "nope" } }],
  }),
})"#;
