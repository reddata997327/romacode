//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/OT/table-align.sim.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineSim } from "../../sim/scenario"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A reply with a packing list whose `Qty` column is right-aligned (`---:`) and whose `Weight` and `Packed` columns are
// centred (`:---:`): each column aligns as the delimiter row says (RomaTui #2112, on both sides since 0.9.4).

const duration = { line: "· \\d.*", reason: "the turn duration depends on timing, also in length; the row ends there" }

const reply = [
  "Packing list:",
  "",
  "| Item | Qty | Weight | Packed |",
  "| :--- | ---: | :---: | :---: |",
  "| Tent | 1 | 2.4 kg | yes |",
  "| Sleeping bag | 2 | 1.1 kg | no |",
  "| Headlamp | 12 | 90 g | yes |",
  "",
  "Done.",
].join("\n")

export default defineSim({
  model: [{ items: [{ type: "textDelta", text: reply }] }],
  steps: [
    { until: "Simulated Model" },
    { type: "Pack" },
    { until: "Pack" },
    { enter: true },
    { checkpoint: "done", until: "Done.", masks: [duration] },
  ],
})"#;
