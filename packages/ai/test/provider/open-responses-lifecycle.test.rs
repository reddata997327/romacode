//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/open-responses-lifecycle.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Effect, Stream } from "effect"
//   import { AI, ai, StreamEvent } from "../../src/effect.js"
//   import { OpenResponses } from "../../src/protocols/open-responses.js"
//   import { configure } from "../../src/providers/openai-compatible-responses.js"
//   import { it } from "../lib/effect.js"
//   import { fixedResponse } from "../lib/http.js"
//   import { sseEvents } from "../lib/sse.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const request = ai.request({
  model: configure({ apiKey: "test-key", baseURL: "https://responses.example.test/v1" }).model("example-model"),
  prompt: "Respond.",
})
const completed = { type: "response.completed", response: { id: "resp_1" } }

const collect = (...input: OpenResponses.Event[]) =>
  Effect.gen(function* () {
    const events = yield* AI.stream(request).pipe(Stream.runCollect, Effect.provide(fixedResponse(sseEvents(...input))))
    expectLifecycle(
      events,
      input.some((event) => event.type === "response.completed"),
    )
    return events
  })

// Deliberately local to these basic-item fixtures, not a general stream validator.
function expectLifecycle(events: ReadonlyArray<StreamEvent>, completed: boolean) {
  const active = { text: new Set<string>(), reasoning: new Set<string>() }
  const tools = new Map<string, "started" | "ended" | "called">()
  events.forEach((event) => {
    if (event.type === "text-start" || event.type === "reasoning-start") {
      const blocks = event.type === "text-start" ? active.text : active.reasoning
      expect(blocks.size).toBe(0)
      blocks.add(event.id)
    }
    if (event.type === "text-delta" || event.type === "reasoning-delta") {
      expect((event.type === "text-delta" ? active.text : active.reasoning).has(event.id)).toBe(true)
    }
    if (event.type === "text-end" || event.type === "reasoning-end") {
      expect((event.type === "text-end" ? active.text : active.reasoning).delete(event.id)).toBe(true)
    }
    if (event.type === "tool-input-start") {
      expect(tools.has(event.id)).toBe(false)
      tools.set(event.id, "started")
    }
    if (event.type === "tool-input-delta") expect(tools.get(event.id)).toBe("started")
    if (event.type === "tool-input-end") {
      expect(tools.get(event.id)).toBe("started")
      tools.set(event.id, "ended")
    }
    if (event.type === "tool-call") {
      expect(tools.get(event.id)).toBe("ended")
      tools.set(event.id, "called")
    }
    // Incomplete responses may leave pending tool inputs without a call.
    if (event.type === "finish" && completed) {
      expect(active.text.size).toBe(0)
      expect(active.reasoning.size).toBe(0)
      expect([...tools.values()].every((status) => status === "called")).toBe(true)
    }
  })
  expect(events.filter((event) => event.type === "finish")).toHaveLength(1)
  expect(events.at(-1)?.type).toBe("finish")
}

describe("Open Responses basic-item lifecycles", () => {
  it.effect("closes implicit summary boundaries", () =>
    Effect.gen(function* () {
      const item = { type: "reasoning", id: "rs_1", encrypted_content: "encrypted-state" }
      const events = yield* collect(
        { type: "response.output_item.added", output_index: 0, item: { ...item, encrypted_content: null } },
        { type: "response.output_item.added", item: { ...item, encrypted_content: null } },
        { type: "response.reasoning_summary_text.delta", item_id: "rs_1", summary_index: 0, delta: "First" },
        { type: "response.reasoning_summary_part.added", item_id: "rs_1", summary_index: 1 },
        { type: "response.reasoning_summary_part.done", item_id: "rs_1", summary_index: 0 },
        { type: "response.reasoning_summary_text.done", item_id: "rs_1", summary_index: 1, text: "Second" },
        // The third part omits both explicit summary boundaries.
        {
          type: "response.reasoning_summary_text.delta",
          output_index: 0,
          item_id: "wrong",
          summary_index: 2,
          delta: "Third",
        },
        { type: "response.output_item.done", item },
        completed,
      )

      expect(events.filter((event) => event.type.startsWith("reasoning-"))).toEqual([
        {
          type: "reasoning-start",
          id: "rs_1:0",
          providerMetadata: { "openai-compatible": { itemId: "rs_1", reasoningEncryptedContent: null } },
        },
        { type: "reasoning-delta", id: "rs_1:0", text: "First" },
        { type: "reasoning-end", id: "rs_1:0", providerMetadata: { "openai-compatible": { itemId: "rs_1" } } },
        {
          type: "reasoning-start",
          id: "rs_1:1",
          providerMetadata: { "openai-compatible": { itemId: "rs_1", reasoningEncryptedContent: null } },
        },
        { type: "reasoning-delta", id: "rs_1:1", text: "Second" },
        { type: "reasoning-end", id: "rs_1:1", providerMetadata: { "openai-compatible": { itemId: "rs_1" } } },
        {
          type: "reasoning-start",
          id: "rs_1:2",
          providerMetadata: { "openai-compatible": { itemId: "rs_1", reasoningEncryptedContent: null } },
        },
        { type: "reasoning-delta", id: "rs_1:2", text: "Third" },
        {
          type: "reasoning-end",
          id: "rs_1:2",
          providerMetadata: { "openai-compatible": { itemId: "rs_1", reasoningEncryptedContent: "encrypted-state" } },
        },
      ])
    }),
  )

  it.effect("preserves done-only reasoning text and encryption", () =>
    Effect.gen(function* () {
      const item = {
        type: "reasoning",
        id: "rs_1",
        encrypted_content: "encrypted-state",
        summary: [{ type: "summary_text", text: "Not streamed" }],
      }
      const events = yield* collect(
        { type: "response.output_item.done", item },
        completed,
        // Route termination must also prevent events after response completion.
        { type: "response.output_item.added", item: { type: "reasoning", id: "rs_after" } },
      )
      expect(events.filter((event) => event.type.startsWith("reasoning-"))).toEqual([
        {
          type: "reasoning-start",
          id: "rs_1",
          providerMetadata: { "openai-compatible": { itemId: "rs_1", reasoningEncryptedContent: "encrypted-state" } },
        },
        {
          type: "reasoning-end",
          id: "rs_1",
          text: "Not streamed",
          providerMetadata: { "openai-compatible": { itemId: "rs_1", reasoningEncryptedContent: "encrypted-state" } },
        },
 "#;
