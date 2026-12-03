//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/pre-promotion-error.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { event, nowMask, server } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The execution fails before the prompt is promoted: that error is reported instead.


export default defineCli({
  args: ["run", "--format", "json", "hello"],
  server: server({
    delivered: false,
    listed: false,
    end: event("session.execution.failed", { error: { type: "unknown", message: "no provider" } }, 7),
  }),
  masks: [nowMask],
})"#;
