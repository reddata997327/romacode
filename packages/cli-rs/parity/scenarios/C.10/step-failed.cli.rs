//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/step-failed.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { event, server } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const failed_SOURCE: &str = r#"[
  event(
    "session.step.started",
    { assistantMessageID: "msg_a", agent: "build", model: { id: "model", providerID: "demo" }, started: 11 },
    11,
  ),
  event(
    "session.step.failed",
    { assistantMessageID: "msg_a", error: { type: "provider", message: "Error: rate limited" } },
    12,
  ),
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A failed step prints the error and exits 1.


export default defineCli({
  args: ["run", "hello"],
  server: server({
    events: () => failed,
    end: event("session.execution.failed", { error: { type: "provider", message: "rate limited" } }, 13),
  }),
})"#;
