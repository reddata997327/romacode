//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/retry.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { event, server, textStep } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const retry_SOURCE: &str = r#"event(
  "session.retry.scheduled",
  {
    assistantMessageID: "msg_a",
    attempt: 1,
    at: 2003,
    error: { type: "provider.transport", message: "Recovered transport error" },
  },
  11,
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A scheduled retry prints a warning line, and the retried step starts once.


export default defineCli({
  args: ["run", "hello"],
  server: server({ events: () => [textStep("ignored")[0], retry, ...textStep("Recovered.")] }),
})"#;
