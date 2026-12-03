//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/agent-declared-json.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { nowMask, server } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `run --format json --agent nope`: the agent switch gets a declared error (400). The JSON error event has
// its message without the tag, as `errorMessage` gives it.


export default defineCli({
  args: ["run", "--format", "json", "--agent", "nope", "hello"],
  server: server({
    routes: [
      {
        method: "POST",
        path: "/api/session/ses_run/agent",
        status: 400,
        json: { _tag: "InvalidRequestError", message: "Unknown agent: nope" },
      },
    ],
  }),
  masks: [nowMask],
})"#;
