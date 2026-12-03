//! Rust counterpart of the TypeScript module `romacode/packages/core/test/session-live-tool-metadata.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Agent } from "@romacode/core/agent"
//   import { Model } from "@romacode/core/model"
//   import { Provider } from "@romacode/core/provider"
//   import { SessionMessage } from "@romacode/core/session/message"
//   import { LiveToolMetadata } from "@romacode/core/session/runner/live-tool-metadata"
//   import { DateTime } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const id = SessionMessage.ID.create()

const message = (state: SessionMessage.ToolState) =>
  SessionMessage.Assistant.make({
    id,
    type: "assistant",
    agent: Agent.ID.make("build"),
    model: { id: Model.ID.make("model"), providerID: Provider.ID.make("provider") },
    content: [
      SessionMessage.AssistantTool.make({
        type: "tool",
        id: "call_1",
        name: "execute",
        state,
        time: { created: DateTime.makeUnsafe(0) },
      }),
    ],
    time: { created: DateTime.makeUnsafe(0) },
  })

const running = message({ status: "running", input: {}, metadata: {} })
const completed = message({ status: "completed", input: {}, content: [{ type: "text", text: "done" }] })

describe("LiveToolMetadata.overlay", () => {
  test("adds progress to running tool parts until the call settles", () => {
    LiveToolMetadata.set(id, "call_1", { background: true, toolCalls: [] })
    expect(LiveToolMetadata.overlay(running)).toMatchObject({
      content: [{ state: { status: "running", metadata: { background: true, toolCalls: [] } } }],
    })
    expect(LiveToolMetadata.overlay(completed)).toEqual(completed)

    LiveToolMetadata.clear(id, "call_1")
    expect(LiveToolMetadata.overlay(running)).toEqual(running)
  })
})"#;
