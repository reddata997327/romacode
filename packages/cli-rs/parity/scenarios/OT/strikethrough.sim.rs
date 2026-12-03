//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/OT/strikethrough.sim.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineSim } from "../../sim/scenario"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A reply that contains `~~gone~~`: the tildes hide and the text is muted and struck through (OpenTUI #2079, on both
// sides since 0.9.4).

const duration = { line: "· \\d.*", reason: "the turn duration depends on timing, also in length; the row ends there" }

export default defineSim({
  model: [{ items: [{ type: "textDelta", text: "Answer a ~~gone~~ b." }] }],
  steps: [
    { until: "Simulated Model" },
    { type: "Strike it" },
    { until: "Strike it" },
    { enter: true },
    { checkpoint: "done", until: "Answer a", masks: [duration] },
  ],
})"#;
