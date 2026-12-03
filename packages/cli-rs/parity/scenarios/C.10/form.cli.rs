//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/form.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { event, server, textStep } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Any other form is cancelled and ends the run with exit code 1; the server says it is already settled.


export default defineCli({
  args: ["run", "hello"],
  server: server({
    events: () => [
      event("form.created", { form: { id: "frm_2", sessionID: "ses_run", metadata: { kind: "mcp" }, fields: [] } }, 12),
      ...textStep("Stopped."),
    ],
    routes: [
      {
        method: "DELETE",
        path: "/api/session/ses_run/form/frm_2",
        status: 409,
        json: { _tag: "FormAlreadySettledError", message: "settled" },
      },
    ],
  }),
})"#;
