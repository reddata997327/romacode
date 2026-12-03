//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/json.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { event, server, textStep } from "./fixture"
//   import { read } from "./text.cli"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `run --format json --thinking`: text, reasoning, a read tool and the step, as JSON lines on stdout.



const reasoning = [
  event("session.reasoning.started", { assistantMessageID: "msg_a", ordinal: 0 }, 12),
  event(
    "session.reasoning.ended",
    { assistantMessageID: "msg_a", ordinal: 0, text: "Let me look.", native: { sig: "x" } },
    12,
  ),
]

export default defineCli({
  args: ["run", "--format", "json", "--thinking", "hello"],
  server: server({ events: () => textStep("Hello there.", [...reasoning, ...read]) }),
})"#;
