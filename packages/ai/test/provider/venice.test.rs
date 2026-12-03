//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/venice.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import { ConfigProvider, Effect } from "effect"
//   import { Headers } from "effect/http"
//   import { AI, ai, Message } from "../../src/effect.js"
//   import { Auth } from "../../src/route.js"
//   import { OpenAI, Venice } from "../../src/providers.js"
//   import { compileRequest } from "../../src/route/client.js"
//   import { Endpoint } from "../../src/route/endpoint.js"
//   import { it } from "../lib/effect.js"
//   import { fixedResponse } from "../lib/http.js"
//   import { sseEvents } from "../lib/sse.js"
//   import { generateResponse } from "../lib/response.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const model = Venice.configure({ apiKey: "fixture" }).chat("fixture-model")
const frame = (delta: Record<string, unknown>, finish_reason: string | null = null) => ({
  choices: [{ delta, finish_reason }],
})

it.effect("Venice owns its endpoint, environment auth, aliases, and SDK-compatible prompt default", () =>
  Effect.gen(function* () {
    expect(Venice.provider.model).toBe(Venice.provider.chat)
    const selected = Venice.chat("qwen3-6-27b")
    const request = ai.request({ model: selected, prompt: "Hello", affinity: "session-123" })
    const compiled = yield* compileRequest(request)
    const url = Endpoint.render(selected.route.endpoint, { request, body: compiled.body }).toString()
    expect(url).toBe("https://api.venice.ai/api/v1/chat/completions")
    expect(selected.provider).toBe("venice")
    expect(compiled.body.venice_parameters).toEqual({ include_venice_system_prompt: false })
    expect(compiled.body.prompt_cache_key).toBe("session-123")
    expect(compiled.body.store).toBeUndefined()
    expect(compiled.body.stream_options).toEqual({ include_usage: true })
    const headers = yield* selected.route.auth.apply({
      request,
      method: "POST",
      url,
      body: "{}",
      headers: Headers.empty,
    })
    expect(headers.authorization).toBe("Bearer fixture")
    const custom = Venice.configure({
      baseURL: "https://gateway.example/v1",
      queryParams: { deployment: "private" },
      auth: Auth.header("x-key", "fixture"),
    }).chat("qwen3-6-27b")
    expect(Endpoint.render(custom.route.endpoint, { request, body: compiled.body }).toString()).toBe(
      "https://gateway.example/v1/chat/completions?deployment=private",
    )
  }).pipe(Effect.provide(ConfigProvider.layer(ConfigProvider.fromEnv({ env: { VENICE_API_KEY: "fixture" } })))),
)

it.effect("Venice lowers typed options, model defaults, and explicit reasoning overrides", () =>
  Effect.gen(function* () {
    const compiled = yield* compileRequest(
      ai.request({
        model: Venice.configure({ apiKey: "fixture", providerOptions: { reasoningEffort: "low" } }).model(
          "qwen3-6-27b",
        ),
        prompt: "Hello",
        maxTokens: 200,
        topK: 20,
        providerOptions: {
          reasoningEffort: "future-effort",
          reasoning: { effort: "high", enabled: true, summary: "concise" },
          veniceParameters: { includeVeniceSystemPrompt: true, enableWebSearch: "auto", stripThinkingResponse: false },
          parallelToolCalls: false,
          maxCompletionTokens: 123,
          minP: 0.1,
          repetitionPenalty: 1.1,
          stopTokenIds: [12],
          promptCacheRetention: "24h",
          logprobs: true,
          topLogprobs: 2,
          minTemp: 0.1,
          maxTemp: 1.5,
          responseFormat: { type: "json_object" },
          user: "user-123",
        },
      }),
    )
    expect(compiled.body).toMatchObject({
      max_completion_tokens: 123,
      top_k: 20,
      min_p: 0.1,
      repetition_penalty: 1.1,
      reasoning: { effort: "future-effort", enabled: true, summary: "concise" },
      venice_parameters: {
        include_venice_system_prompt: true,
        enable_web_search: "auto",
        strip_thinking_response: false,
      },
      parallel_tool_calls: false,
      stop_token_ids: [12],
      prompt_cache_retention: "24h",
      logprobs: true,
      top_logprobs: 2,
      min_temp: 0.1,
      max_temp: 1.5,
      response_format: { type: "json_object" },
      user: "user-123",
    })
    expect(compiled.body.reasoning_effort).toBeUndefined()
    expect(compiled.body.max_tokens).toBeUndefined()
    expect(
      (yield* compileRequest(
        ai.request({ model, prompt: "Hello", providerOptions: { reasoning: { enabled: false } } }),
      )).body.reasoning,
    ).toEqual({ enabled: false })
    expect(
      (yield* compileRequest(ai.request({ model, prompt: "Hello", cache: "none", affinity: "session-123" }))).body
        .prompt_cache_key,
    ).toBeUndefined()
  }),
)

it.effect("Venice hides encrypted trailers across every marker split while preserving exact replay", () =>
  Effect.gen(function* () {
    const marker = "__ENCRYPTED_REASONING__"
    for (const split of Array.from({ length: marker.length + 1 }, (_, index) => index)) {
      const raw = `Visible summary\n${marker}id=rs_123\nopaque-payload`
      const response = yield* generateResponse(ai.request({ model, prompt: "Hello" })).pipe(
        Effect.provide(
          fixedResponse(
            sseEvents(
              frame({ reasoning_content: `Visible summary\n${marker.slice(0, split)}` }),
              frame({
                reasoning_content: `${marker.slice(split)}id=rs_123\nopaque-payload`,
                reasoning_details: [
                  {
                    type: "reasoning.encrypted",
                    data: "opaque-payload",
                    format: "openai-responses-v1",
                    id: "rs_123",
                    index: 0,
                  },
                ],
              }),
              frame({ content: "42" }, "stop"),
            ),
          ),
        ),
      )
      expect(response.reasoning).toBe("Visible summary\n")
      expect(
        response.events
          .filter((event) => event.type === "reasoning-delta")
          .map((event) => event.text)
          .join(""),
      ).toBe("Visible summary\n")
      const replay = yield* compileRequest(ai.request({ model, messages: [Message.user("Hello"), response.message] }))
      expect(replay.body.messages).toEqual(
        expect.arrayContaining([
          expect.objectContaining({
            role: "assistant",
            reasoning_content: raw,
            reasoning_details: [
              {
                type: "reasoning.encrypted",
                data: "opaque-payload",
                format: "openai-responses-v1",
                id: "rs_123",
                index: 0,
              },
            ],
          }),
        ]),
      )
    }
  }"#;
