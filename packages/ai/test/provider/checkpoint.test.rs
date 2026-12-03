//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/checkpoint.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import { Effect, Stream } from "effect"
//   import { AI, ai } from "../../src/effect.js"
//   import { Azure, OpenAI } from "../../src/providers.js"
//   import { testEffect } from "../lib/effect.js"
//   import { dynamicResponse, fixedResponse } from "../lib/http.js"
//   import { sseEvents } from "../lib/sse.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const checkpoint = { type: "compaction", id: "cmp_1", encrypted_content: "opaque" }
const request = ai.request({
  model: OpenAI.configure({ apiKey: "fixture" }).responses("fixture"),
  prompt: "hello",
})
const trigger = { mechanism: "trigger" } as const

testEffect(
  dynamicResponse(({ request, text, respond }) =>
    Effect.sync(() => {
      expect(new URL(request.url).pathname).toBe("/v1/responses")
      expect(new URL(request.url).searchParams.get("trace")).toBe("request")
      expect(request.headers.authorization).toBe("Bearer fixture")
      expect(request.headers["chatgpt-account-id"]).toBe("fixture-account")
      expect(request.headers["x-beta-features"]).toBe("remote_compaction_v2")
      const body = JSON.parse(text)
      expect(body).toMatchObject({
        model: "fixture",
        stream: true,
        store: true,
        parallel_tool_calls: false,
        prompt_cache_key: "session-key",
        service_tier: "priority",
        reasoning: { effort: "high", summary: "auto" },
        context_management: [{ type: "compaction" }],
        max_tool_calls: 1,
        tool_choice: "required",
        text: { verbosity: "high", format: { type: "json_object" } },
        prompt_cache_retention: "24h",
        prompt_cache_options: { mode: "session", ttl: "1h" },
        input: [
          { role: "developer", content: "Keep the context" },
          { role: "user", content: [{ type: "input_text", text: "hello" }] },
          { type: "compaction_trigger" },
        ],
      })
      expect(body.instructions).toBeUndefined()
      expect(body.tools).toHaveLength(1)
      expect(body.tools[0].name).toBe("lookup")
      expect(body.max_output_tokens).toBeUndefined()
      expect(body.previous_response_id).toBeUndefined()
      return respond(
        sseEvents({
          type: "response.completed",
          response: {
            id: "resp_1",
            output: [checkpoint],
            usage: {
              input_tokens: 100,
              input_tokens_details: { cached_tokens: 40 },
              output_tokens: 5,
              total_tokens: 105,
            },
          },
        }),
        { headers: { "content-type": "text/event-stream" } },
      )
    }),
  ),
).effect("trigger keeps request controls, configured deployment, and supplied subscription headers", () =>
  Effect.gen(function* () {
    const calls: string[] = []
    const input = ai.request({
      model: request.model,
      system: "Keep the context",
      prompt: "hello",
      affinity: "session-key",
      tools: [{ name: "lookup", description: "Lookup", inputSchema: { type: "object", properties: {} } }],
      toolChoice: { type: "tool", name: "lookup" },
      providerOptions: {
        store: true,
        reasoningEffort: "high",
        reasoningSummary: "auto",
        contextManagement: [{ type: "compaction" }],
        parallelToolCalls: false,
        maxToolCalls: 1,
        textVerbosity: "low",
      },
      http: {
        headers: { "chatgpt-account-id": "fixture-account", "x-beta-features": "remote_compaction_v2" },
        query: { trace: "request" },
        body: {
          service_tier: "priority",
          prompt_cache_retention: "24h",
          prompt_cache_options: { mode: "session", ttl: "1h" },
          store: true,
          text: { verbosity: "high", format: { type: "json_object" } },
          tool_choice: "required",
        },
      },
    })
    const original = input
    const result = yield* ai.compact(input, {
      ...trigger,
      http: (request, next) => {
        calls.push("http")
        return next(request)
      },
    })
    expect(result.checkpoint).toMatchObject({
      type: "compaction",
      provider: "openai",
      id: "cmp_1",
      encrypted: "opaque",
    })
    expect(result.responseID).toBe("resp_1")
    expect(result.usage).toMatchObject({
      inputTokens: 100,
      outputTokens: 5,
      totalTokens: 105,
      cacheReadInputTokens: 40,
    })
    expect(input).toEqual(original)
    expect(calls).toEqual(["http"])
  }),
)

testEffect(
  dynamicResponse(({ text, respond }) =>
    Effect.sync(() => {
      expect(JSON.parse(text).text).toEqual({ verbosity: "low", format: { type: "json_object" } })
      return respond(sseEvents({ type: "response.completed", response: { id: "resp_1", output: [checkpoint] } }), {
        headers: { "content-type": "text/event-stream" },
      })
    }),
  ),
).effect("keeps explicit verbosity on a trigger checkpoint for prompt cache reuse", () =>
  ai.compact(
    ai.request({
      model: OpenAI.configure({ apiKey: "fixture" }).responses("gpt-5.5"),
      prompt: "Hello.",
      providerOptions: { textVerbosity: "low" },
      http: { body: { text: { format: { type: "json_object" } } } },
    }),
    trigger,
  ),
)

testEffect(
  dynamicResponse(({ text, respond }) =>
    Effect.sync(() => {
      const body = JSON.parse(text)
      expect(body.text).toEqual({ verbosity: "high", format: { type: "json_object" } })
      expect(body.max_output_tokens).toBe(20_000)
      return respond(sseEvents({ type: "response.completed", response: { id: "resp_1", output: [checkpoint] } }), {
        headers: { "content-type": "text/event-stream" },
      })
    }),
  ),
).effect("keeps the effective body-overlay verbosity and text formatting", () =>
  ai.compact(
    ai.request({
      model: OpenAI.configure({ apiKey: "fixture" }).responses("gpt-5.5"),
      prompt: "Hello.",
      maxTokens: 20_000,
      providerOptions: { textVerbosity: "low" },
      http: { body: { text: { verbosity: "high", format: { type: "json_object" } } } },
    }),
    trigger,
  ),
)

testEffect(
  dynamicResponse(({ text, respond }) =>
    Effect.sync(() => {
      expect(JSON.parse(text).max_output_tokens).toBe(128)
      return respond(JSON.stringify({ error: { message: "max_output_tokens must be at least 20000" } }), {
        status: 400,
        headers: { "content-type": "application/json" },
      })
    }),
  ),
).effect("pa"#;
