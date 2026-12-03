//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/vercel-ai-gateway.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import { ConfigProvider, Effect } from "effect"
//   import { AI, ai, CacheHint, StreamEvent, Message } from "../../src/effect.js"
//   import { VercelAIGateway } from "../../src/providers/vercel-ai-gateway.js"
//   import { compileRequest } from "../../src/route/client.js"
//   import { it } from "../lib/effect.js"
//   import { dynamicResponse } from "../lib/http.js"
//   import { sseEvents } from "../lib/sse.js"
//   import { isRetryable } from "../../src/provider-error.js"
//   import { generateResponse } from "../lib/response.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"it.effect("Gateway defaults preserve full model IDs and select the requested families", () =>
  Effect.gen(function* () {
    const gateway = VercelAIGateway.configure({ apiKey: "fixture" })
    for (const [id, path] of [
      ["openai/gpt-6.1", "/responses"],
      ["meta/muse-spark-1.3", "/chat/completions"],
      ["spacexai/grok-4.7", "/responses"],
      ["meta/llama-4", "/messages"],
      ["openai/gpt-oss-120b", "/responses"],
      ["anthropic/claude-sonnet-5.5", "/messages"],
      ["google/gemini-3.8-flash", "/messages"],
      ["moonshotai/kimi-k3", "/messages"],
      ["deepseek/deepseek-v4.1-flash", "/messages"],
    ]) {
      const model = gateway.model(id)
      expect(model.id).toBe(id)
      expect(model.provider).toBe("vercel-ai-gateway")
      expect(model.route.endpoint.path).toBe(path)
      const compiled = yield* compileRequest(ai.request({ model, prompt: "Hello" }))
      expect(compiled.body.model).toBe(id)
      expect(compiled.body.providerOptions).toBeUndefined()
    }
  }),
)

it.effect("Gateway Messages applies inline cache markers only for Anthropic and Qwen models", () =>
  Effect.gen(function* () {
    const gateway = VercelAIGateway.configure({ apiKey: "fixture" })
    const input = {
      system: "System prompt",
      tools: [{ name: "lookup", description: "Lookup", inputSchema: { type: "object" } }],
      prompt: "Hello",
    }
    const claude = yield* compileRequest(
      ai.request({ ...input, model: gateway.messages("anthropic/claude-sonnet-5.5") }),
    )
    expect(claude.body).toMatchObject({
      tools: [{ name: "lookup", cache_control: { type: "ephemeral" } }],
      system: [{ type: "text", text: "System prompt", cache_control: { type: "ephemeral" } }],
      messages: [{ role: "user", content: [{ type: "text", text: "Hello", cache_control: { type: "ephemeral" } }] }],
    })
    const qwen = yield* compileRequest(ai.request({ ...input, model: gateway.messages("alibaba/qwen3.8-max") }))
    expect(qwen.body).toMatchObject({
      tools: [{ name: "lookup", cache_control: undefined }],
      system: [{ type: "text", text: "System prompt", cache_control: { type: "ephemeral" } }],
      messages: [{ role: "user", content: [{ type: "text", text: "Hello", cache_control: { type: "ephemeral" } }] }],
    })
    const gemini = yield* compileRequest(ai.request({ ...input, model: gateway.messages("google/gemini-3.8-flash") }))
    expect(JSON.stringify(gemini.body)).not.toContain("cache_control")
  }),
)

it.effect("Gateway keeps distinct system blocks, cache hints, and upstream-scoped controls", () =>
  Effect.gen(function* () {
    const compiled = yield* compileRequest(
      ai.request({
        model: VercelAIGateway.configure({ apiKey: "fixture" }).messages("anthropic/claude-sonnet-5.5"),
        system: [
          { type: "text", text: "Stable", cache: new CacheHint({ type: "ephemeral" }) },
          { type: "text", text: "Project" },
        ],
        prompt: "Hello",
        cache: "none",
        providerOptions: {
          gateway: { only: ["anthropic", "bedrock"], order: ["bedrock"], zeroDataRetention: true },
          upstream: {
            anthropic: { thinking: { type: "adaptive" } },
            bedrock: { reasoningConfig: { type: "adaptive" } },
          },
        },
      }),
    )
    expect(compiled.body.system).toEqual([
      { type: "text", text: "Stable", cache_control: { type: "ephemeral" } },
      { type: "text", text: "Project" },
    ])
    expect(compiled.body.providerOptions).toEqual({
      gateway: { only: ["anthropic", "bedrock"], order: ["bedrock"], zeroDataRetention: true },
      anthropic: { thinking: { type: "adaptive" } },
      bedrock: { reasoningConfig: { type: "adaptive" } },
    })
  }),
)

it.effect("Gateway effort settings lower to the selected API", () =>
  Effect.gen(function* () {
    const gateway = VercelAIGateway.configure({ apiKey: "fixture", providerOptions: { reasoningEffort: "high" } })
    const messages = yield* compileRequest(
      ai.request({ model: gateway.messages("anthropic/claude-sonnet-5.5"), prompt: "Hello" }),
    )
    expect(messages.body).toMatchObject({ thinking: { type: "adaptive" }, output_config: { effort: "high" } })
    const responses = yield* compileRequest(
      ai.request({ model: gateway.responses("openai/gpt-6-luna"), prompt: "Hello" }),
    )
    expect(responses.body).toMatchObject({
      reasoning: { effort: "high" },
      store: false,
      include: ["reasoning.encrypted_content"],
    })
    const chat = yield* compileRequest(ai.request({ model: gateway.chat("google/gemini-3.8-flash"), prompt: "Hello" }))
    expect(chat.body).toMatchObject({ reasoning_effort: "high" })
  }),
)

it.effect("Gateway Responses keeps cache-key and cache controls out of upstream namespaces", () =>
  Effect.gen(function* () {
    const compiled = yield* compileRequest(
      ai.request({
        model: VercelAIGateway.configure({ apiKey: "fixture" }).responses("openai/gpt-6-luna"),
        prompt: "Hello",
        affinity: "opaque-session",
        providerOptions: { cacheTTL: "1h", cacheAnchorItems: 1 },
      }),
    )
    expect(compiled.body).toMatchObject({ prompt_cache_key: "opaque-session", cache_ttl: "1h", cache_anchor_items: 1 })
    expect(compiled.body.providerOptions).toBeUndefined()
  }),
)

it.effect("Gateway Messages preserves signatures and billing metadata through tool continuation", () =>
  Effect.gen(function* () {
    const model = VercelAIGateway.configure({ apiKey: "fixture" }).messages("anthropic/claude-sonnet-5.5")
    const response = yield* generateResponse(ai.request({ model, prompt: "Hello" })).pipe(
      Effect.provide(
        dynamicResponse((input) =>
          Effect.sync(() => {
            expect(input.request.url).toBe("https://ai-gateway.vercel.sh/v1/messages")
            expect(input.request.headers.authorization).toBe("Bearer fixture")
            return input.respond(
              sseEvents(
                {
                "#;
