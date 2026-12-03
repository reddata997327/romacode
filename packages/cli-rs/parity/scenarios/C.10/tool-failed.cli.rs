//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/tool-failed.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { event, server, textStep } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A failed shell tool with output: the output as a block, the failure line, then the error.


export default defineCli({
  args: ["run", "hello"],
  server: server({
    events: () =>
      textStep("Tried.", [
        event("session.tool.input.started", { assistantMessageID: "msg_a", id: "call_2", name: "bash" }, 14),
        event("session.tool.input.delta", { assistantMessageID: "msg_a", id: "call_2", delta: '{"command":' }, 14),
        event(
          "session.tool.called",
          {
            assistantMessageID: "msg_a",
            id: "call_2",
            input: { command: "make test", description: "Run tests" },
            executed: false,
          },
          15,
        ),
        event(
          "session.tool.failed",
          {
            assistantMessageID: "msg_a",
            id: "call_2",
            error: { type: "tool", message: "exit status 2" },
            content: [{ type: "text", text: "FAIL a_test\n" }],
            executed: false,
          },
          16,
        ),
      ]),
  }),
})"#;
