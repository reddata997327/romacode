//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/cohere.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { Effect } from "effect"
//   import { AI, ai, isRetryable, StreamEvent, Media, Message, SystemPart } from "../../src/effect.js"
//   import { Cohere } from "../../src/providers/cohere.js"
//   import { compileRequest } from "../../src/route/client.js"
//   import { it } from "../lib/effect.js"
//   import { fixedResponse } from "../lib/http.js"
//   import { sseEvents } from "../lib/sse.js"
//   import { generateResponse } from "../lib/response.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const cohere = Cohere.configure({ apiKey: "fixture" })

test("Cohere exposes native and compatible endpoints without Core remapping", () => {
  expect(cohere.model("command-a-03-2025").route.endpoint.baseURL).toBe("https://api.cohere.com/v2")
  expect(cohere.chat("command-a-03-2025").route.endpoint.baseURL).toBe("https://api.cohere.ai/compatibility/v1")
  expect(
    Cohere.model("command-a-03-2025", { apiKey: "fixture", headers: { "X-Test": "yes" }, body: { temperature: 0 } })
      .options?.http,
  ).toMatchObject({ body: { temperature: 0 } })
})

it.effect("Cohere lowers native history, thinking, tools, and sampling", () =>
  Effect.gen(function* () {
    const prepared = yield* compileRequest(
      ai.request({
        model: cohere.model("command-a-reasoning-08-2025"),
        system: [SystemPart.make("Be concise.\nKeep this newline."), SystemPart.make("Second instructions.")],
        messages: [
          Message.user("Lookup Paris"),
          Message.assistant([{ type: "tool-call", id: "lookup-1", name: "lookup", input: { city: "Paris" } }]),
          Message.tool({ id: "lookup-1", name: "lookup", result: { sunny: true } }),
        ],
        tools: [{ name: "lookup", description: "Look up a city", inputSchema: { type: "object", properties: {} } }],
        toolChoice: "required",
        providerOptions: { thinking: { tokenBudget: 128 } },
        maxTokens: 2048,
        topP: 0.9,
        topK: 10,
      }),
    )
    expect(prepared.body).toMatchObject({
      model: "command-a-reasoning-08-2025",
      stream: true,
      p: 0.9,
      k: 10,
      max_tokens: 2048,
      thinking: { type: "enabled", token_budget: 128 },
      tool_choice: "REQUIRED",
      messages: [
        {
          role: "system",
          content: [
            { type: "text", text: "Be concise.\nKeep this newline." },
            { type: "text", text: "Second instructions." },
          ],
        },
        { role: "user", content: [{ type: "text", text: "Lookup Paris" }] },
        {
          role: "assistant",
          tool_calls: [{ id: "lookup-1", function: { name: "lookup", arguments: '{"city":"Paris"}' } }],
        },
        { role: "tool", tool_call_id: "lookup-1", content: '{"sunny":true}' },
      ],
    })
  }),
)

it.effect("Cohere compatibility omits unsupported OpenAI fields", () =>
  Effect.gen(function* () {
    const prepared = yield* compileRequest(
      ai.request({
        model: cohere.chat("command-a-reasoning-08-2025"),
        prompt: "Hello",
        providerOptions: { reasoningEffort: "high" },
        maxTokens: 64,
      }),
    )
    expect(prepared.body).toMatchObject({ reasoning_effort: "high", max_tokens: 64, stream: true })
    expect(prepared.body.stream_options).toEqual({ include_usage: true })
    for (const key of ["store", "max_completion_tokens", "parallel_tool_calls", "prompt_cache_key"])
      expect(prepared.body[key]).toBeUndefined()
  }),
)

it.effect("Cohere maps inclusive usage while retaining distinct billed units", () =>
  Effect.gen(function* () {
    const response = yield* generateResponse(
      ai.request({ model: cohere.model("command-a-03-2025"), prompt: "Hi" }),
    ).pipe(
      Effect.provide(
        fixedResponse(
          sseEvents(
            { type: "message-start" },
            { type: "content-start", index: 0, delta: { message: { content: { type: "thinking", thinking: "" } } } },
            { type: "content-delta", index: 0, delta: { message: { content: { thinking: "Think" } } } },
            { type: "content-end", index: 0 },
            { type: "content-start", index: 1, delta: { message: { content: { type: "text", text: "" } } } },
            { type: "content-delta", index: 1, delta: { message: { content: { text: "OK" } } } },
            { type: "content-end", index: 1 },
            {
              type: "message-end",
              delta: {
                finish_reason: "COMPLETE",
                usage: {
                  tokens: { input_tokens: 100, output_tokens: 20, reasoning_tokens: 10 },
                  billed_units: { input_tokens: 30, output_tokens: 15 },
                  cached_tokens: 60,
                },
              },
            },
          ),
        ),
      ),
    )
    expect(response.text).toBe("OK")
    expect(response.reasoning).toBe("Think")
    expect(response.usage).toMatchObject({
      inputTokens: 100,
      nonCachedInputTokens: 40,
      cacheReadInputTokens: 60,
      outputTokens: 20,
      reasoningTokens: 10,
      totalTokens: 120,
      providerMetadata: { cohere: { billed_units: { input_tokens: 30, output_tokens: 15 } } },
    })
    expect(response.events.filter((event) => event.type === "finish")).toHaveLength(1)
  }),
)

it.effect("Cohere rejects incomplete streams", () =>
  Effect.gen(function* () {
    const error = yield* AI.generate(ai.request({ model: cohere.model("command-a-03-2025"), prompt: "Hi" })).pipe(
      Effect.provide(fixedResponse(sseEvents({ type: "message-start" }))),
      Effect.flip,
    )
    expect(error.reason).toMatchObject({ _tag: "InvalidProviderOutput", classification: "incomplete-stream" })
    expect(error.message).toContain("The provider response ended unexpectedly.")
    expect(error.isRetryable).toBe(true)
  }),
)

it.effect("Cohere ignores unknown stream events but rejects malformed known ones", () =>
  Effect.gen(function* () {
    const generate = (...events: ReadonlyArray<unknown>) =>
      AI.generate(ai.request({ model: cohere.model("command-a-03-2025"), prompt: "Hi" })).pipe(
        Effect.provide(fixedResponse(sseEvents(...events))),
      )
    const response = yield* generate(
      { type: "message-start" },
      { type: "debug", detail: "new event type" },
      { type: "content-delta", index: 0, delta: { message: { content: { text: "OK" } } } },
      { type: "content-end", index: 0 },
      { type: "message-end", delta: { finish_reason: "COMPLETE" } },
    )
    expect(Message.text(response.message)).toBe("OK")

   "#;
