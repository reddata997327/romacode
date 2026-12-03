//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/text.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { event, server, textStep } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const read_SOURCE: &str = r#"[
  event("session.tool.input.started", { assistantMessageID: "msg_a", id: "call_1", name: "read" }, 14),
  event(
    "session.tool.called",
    {
      assistantMessageID: "msg_a",
      id: "call_1",
      input: { filePath: "/tmp/run/src/a.ts", offset: 1, limit: 20 },
      executed: false,
    },
    15,
  ),
  event(
    "session.tool.success",
    {
      assistantMessageID: "msg_a",
      id: "call_1",
      content: [{ type: "text", text: "1: const a = 1" }],
      metadata: {},
      executed: false,
    },
    16,
  ),
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `run hello`: a step with text and a read tool, printed as text (stdout is a pipe, so the text goes there
// and the step and tool lines go to stderr).


export default defineCli({
  args: ["run", "hello", "world"],
  server: server({ events: () => textStep("Hello there.", read) }),
})"#;
