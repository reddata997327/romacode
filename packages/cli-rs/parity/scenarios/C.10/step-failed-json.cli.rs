//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/step-failed-json.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { event, nowMask, server } from "./fixture"
//   import { failed } from "./step-failed.cli"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// As `step-failed`, in JSON.



export default defineCli({
  args: ["run", "--format", "json", "hello"],
  server: server({
    events: () => failed,
    end: event("session.execution.failed", { error: { type: "provider", message: "rate limited" } }, 13),
  }),
  // The final error is stamped with `Date.now()`.
  masks: [nowMask],
})"#;
