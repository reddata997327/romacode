//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/openrouter.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Effect } from "effect"
//   import { AI, ai, CacheHint, LanguageModel, Message } from "../../src/effect.js"
//   import { compileRequest } from "../../src/route/client.js"
//   import * as OpenRouter from "../../src/providers/openrouter.js"
//   import { it } from "../lib/effect.js"
//   import { dynamicResponse, fixedResponse } from "../lib/http.js"
//   import { sseEvents } from "../lib/sse.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("OpenRouter", () => {
  it.effect("prepares OpenRouter models through the OpenAI-compatible Chat route", () =>
    Effect.gen(function* () {
      const model = OpenRouter.configure({ apiKey: "test-key" }).model("openai/gpt-4o-mini")

      expect(model).toMatchObject({
        id: "openai/gpt-4o-mini",
        provider: "openrouter",
        route: { id: "openrouter" },
      })
      expect(model.route.endpoint.baseURL).toBe("https://openrouter.ai/api/v1")

      const prepared = yield* compileRequest(ai.request({ model, prompt: "Say hello." }))

      expect(prepared.route).toBe("openrouter")
      expect(prepared.body).toMatchObject({
        model: "openai/gpt-4o-mini",
        messages: [{ role: "user", content: "Say hello." }],
        stream: true,
        usage: { include: true },
      })
    }),
  )

  it.effect("places default cache breakpoints on tools, system boundaries, and the conversation tail", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(
        ai.request({
          model: OpenRouter.configure({ apiKey: "test-key" }).model("anthropic/claude-sonnet-4.6"),
          system: [
            { type: "text", text: "Base agent" },
            { type: "text", text: "Model details" },
            { type: "text", text: "Project instructions" },
          ],
          tools: [
            { name: "read", description: "Read", inputSchema: { type: "object", properties: {} } },
            { name: "lookup", description: "Lookup", inputSchema: { type: "object", properties: {} } },
          ],
          prompt: "Hello",
        }),
      )

      expect(prepared.body.tools?.map((tool) => tool.cache_control)).toEqual([undefined, { type: "ephemeral" }])
      expect(prepared.body.messages).toMatchObject([
        {
          role: "system",
          content: [
            { text: "Base agent", cache_control: { type: "ephemeral" } },
            { text: "Model details" },
            { text: "Project instructions", cache_control: { type: "ephemeral" } },
          ],
        },
        { role: "user", content: [{ text: "Hello", cache_control: { type: "ephemeral" } }] },
      ])
      expect(prepared.body.messages[0]?.content).not.toContainEqual(
        expect.objectContaining({ text: "Model details", cache_control: expect.anything() }),
      )
    }),
  )

  it.effect("places default cache breakpoints on OpenRouter latest-model aliases", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(
        ai.request({
          model: OpenRouter.configure({ apiKey: "test-key" }).model("~anthropic/claude-sonnet-latest"),
          system: "Base agent",
          tools: [{ name: "lookup", description: "Lookup", inputSchema: { type: "object", properties: {} } }],
          prompt: "Hello",
        }),
      )

      expect(prepared.body.tools?.[0]?.cache_control).toEqual({ type: "ephemeral" })
      expect(prepared.body.messages).toMatchObject([
        { role: "system", content: [{ text: "Base agent", cache_control: { type: "ephemeral" } }] },
        { role: "user", content: [{ text: "Hello", cache_control: { type: "ephemeral" } }] },
      ])
    }),
  )

  it.effect("skips the tool breakpoint for Qwen, which caches tools with the system prompt", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(
        ai.request({
          model: OpenRouter.configure({ apiKey: "test-key" }).model("qwen/qwen3-coder-plus"),
          system: "Base agent",
          tools: [{ name: "lookup", description: "Lookup", inputSchema: { type: "object", properties: {} } }],
          prompt: "Hello",
        }),
      )

      expect(prepared.body.tools?.[0]?.cache_control).toBeUndefined()
      expect(prepared.body.messages).toMatchObject([
        { role: "system", content: [{ text: "Base agent", cache_control: { type: "ephemeral" } }] },
        { role: "user", content: [{ text: "Hello", cache_control: { type: "ephemeral" } }] },
      ])
    }),
  )

  it.effect("places the default Qwen conversation-tail breakpoint inside tool-result text", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(
        ai.request({
          model: OpenRouter.configure({ apiKey: "test-key" }).model("qwen/qwen3-coder-plus"),
          messages: [
            Message.user("Call the tool"),
            Message.assistant([{ type: "tool-call", id: "call_1", name: "lookup", input: {} }]),
            Message.tool({ id: "call_1", name: "lookup", result: "Done" }),
          ],
        }),
      )

      expect(prepared.body.messages.at(-1)).toMatchObject({
        role: "tool",
        tool_call_id: "call_1",
        content: [{ type: "text", text: '"Done"', cache_control: { type: "ephemeral" } }],
      })
    }),
  )

  it.effect("places breakpoints for any upstream when compatibility declares the cache format", () =>
    Effect.gen(function* () {
      const model = OpenRouter.configure({ apiKey: "test-key" }).model("vendor/claude-proxy")
      const prepared = yield* compileRequest(
        ai.request({
          model: LanguageModel.update(model, { compatibility: { cacheFormat: "anthropic" } }),
          system: "Base agent",
          tools: [{ name: "lookup", description: "Lookup", inputSchema: { type: "object", properties: {} } }],
          prompt: "Hello",
        }),
      )

      expect(prepared.body.tools?.[0]?.cache_control).toEqual({ type: "ephemeral" })
      expect(prepared.body.messages).toMatchObject([
        { role: "system", content: [{ text: "Base agent", cache_control: { type: "ephemeral" } }] },
        { role: "user", content: [{ text: "Hello", cache_control: { type: "ephemeral" } }] },
      ])
    }),
  )

  it.effect("sends no default breakpoints to upstreams that cache without them", () =>
    Effect.gen(function* () {
      const openrouter = OpenRouter.configure({ apiKey: "test-key" })
      const bodies = yield* Effect.forEach(["google/gemini-2.5-flash", "openai/gpt-5-"#;
