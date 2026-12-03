//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/interrupted.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { event, nowMask, server, textStep } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// An interruption the user did not ask for is an error.


export default defineCli({
  args: ["run", "--format", "json", "hello"],
  server: server({
    events: () => textStep("partial"),
    end: event("session.execution.interrupted", { reason: "shutdown" }, 30),
  }),
  // The final error is stamped with `Date.now()`.
  masks: [nowMask],
})"#;
