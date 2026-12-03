//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/E.2/running-reply-low.app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import base from "./running-reply.app"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `running-reply.app.ts` at the default transcript verbosity (low, #63207): the streaming reasoning and the
// running shell call fold into one status row.

export default {
  ...base,
  config: { experimental: { "new-designs": true } },
  steps: base.steps.map((step) =>
    "checkpoint" in step && step.checkpoint !== "waiting" ? { ...step, until: "esc interrupt" } : step,
  ),
}"#;
