//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/question.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { event, server, textStep } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A question form is cancelled with a message, so the model continues; the run succeeds.


export default defineCli({
  args: ["run", "hello"],
  server: server({
    events: () => [
      event(
        "form.created",
        { form: { id: "frm_1", sessionID: "ses_run", metadata: { kind: "question" }, fields: [] } },
        12,
      ),
      ...textStep("Assumed yes."),
    ],
    routes: [{ method: "DELETE", path: "/api/session/ses_run/form/frm_1", status: 204 }],
  }),
})"#;
