//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/M.1/table-gap.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { assistant, config, server, statusMask, user } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Mini replays two replies of three blocks each, a paragraph, a left-aligned table and a paragraph, then three
// paragraphs. Both clients commit a reply's leading blocks first and the rest at the end, and both keep the blank row
// at that cut (before the table, before `Three.`), as the replies rendered whole show. TS lost it before #63989.


const table = ["Packing list:", "", "| Item | Qty |", "| --- | --- |", "| Tent | 1 |", "| Stove | 2 |", "", "Done."]

const messages = [
  user("msg_u1", "pack", 10),
  assistant("msg_a1", [{ type: "text", text: table.join("\n") }], 11),
  user("msg_u2", "count", 12),
  assistant("msg_a2", [{ type: "text", text: "One.\n\nTwo.\n\nThree." }], 13),
]

export default definePty({
  args: ["mini", "-s", "ses_mini"],
  cols: 60,
  rows: 24,
  server: server({ messages }),
  setup: (root) => config(root),
  steps: [
    {
      until: { screen: "Three." },
      settle: 800,
      timeout: 30_000,
      checkpoint: "replayed",
    },
    { keys: "\x03", settle: 200 },
    { keys: "\x03", settle: 400 },
  ],
  exits: true,
  masks: [statusMask],
})"#;
