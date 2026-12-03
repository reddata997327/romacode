//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/OT/brackets-escapes.sim.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineSim } from "../../sim/scenario"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A reply with a bracketed label that is not a link and a backslash escape: the brackets show and the backslash
// goes, as CommonMark says (OpenTUI #2049, on both sides since 0.9.4).

const duration = { line: "· \\d.*", reason: "the turn duration depends on timing, also in length; the row ends there" }

export default defineSim({
  model: [
    {
      items: [
        {
          type: "textDelta",
          text: ["[shell] hello-again", "", 'Invalid arguments for tool \\"prune\\".'].join("\n"),
        },
      ],
    },
  ],
  steps: [
    { until: "Simulated Model" },
    { type: "Show the labels" },
    { until: "Show the labels" },
    { enter: true },
    { checkpoint: "done", until: "prune", masks: [duration] },
  ],
})"#;
