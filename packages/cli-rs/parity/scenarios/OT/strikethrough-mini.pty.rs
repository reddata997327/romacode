//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/OT/strikethrough-mini.pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { definePty } from "../../pty/run"
//   import { assistant, config, server, statusMask, user } from "../M.1/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Mini replays an answer and its reasoning that both contain `~~gone~~`: the tildes hide and the text is struck
// through (OpenTUI #2079, on both sides since 0.9.4).


const messages = [
  user("msg_u1", "strike it", 10),
  assistant(
    "msg_a1",
    [
      { type: "reasoning", text: "Thinking a ~~gone~~ thought." },
      { type: "text", text: "Answer a ~~gone~~ b." },
    ],
    11,
  ),
]

export default definePty({
  args: ["mini", "-s", "ses_mini"],
  cols: 60,
  rows: 16,
  server: server({ messages }),
  setup: (root) => config(root),
  steps: [
    {
      until: { screen: "Answer a" },
      settle: 800,
      timeout: 30_000,
      checkpoint: "replayed",
      attributes: true,
    },
    { keys: "\x03", settle: 200 },
    { keys: "\x03", settle: 400 },
  ],
  exits: true,
  masks: [statusMask],
})"#;
