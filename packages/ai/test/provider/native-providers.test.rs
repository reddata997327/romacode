//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/native-providers.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { ConfigProvider, Effect } from "effect"
//   import { HttpClientRequest } from "effect/http"
//   import { ai, Message, ToolDefinition } from "../../src/effect.js"
//   import {
//   import { compileRequest } from "../../src/route/client.js"
//   import { it } from "../lib/effect.js"
//   import { dynamicResponse } from "../lib/http.js"
//   import { sseEvents } from "../lib/sse.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("native OpenAI-compatible providers", () => {
  test("assigns provider-owned metadata namespaces across native routes", () => {
    const vertex = { project: "project", accessToken: "token" }
    const providers = [
      [OpenAI.configure({ apiKey: "test" }).chat("model"), "openai"],
      [OpenAI.configure({ apiKey: "test" }).responses("model"), "openai"],
      [Azure.configure({ resourceName: "resource", apiKey: "test" }).chat("model"), "azure"],
      [Azure.configure({ resourceName: "resource", apiKey: "test" }).responses("model"), "azure"],
      [AmazonBedrock.configure({ apiKey: "test" }).model("model"), "bedrock"],
      [AmazonBedrockMantle.configure({ apiKey: "test" }).chat("model"), "mantle"],
      [AmazonBedrockMantle.configure({ apiKey: "test" }).messages("model"), "mantle"],
      [AmazonBedrockMantle.configure({ apiKey: "test" }).responses("model"), "mantle"],
      [Google.configure({ apiKey: "test" }).model("model"), "google"],
      [GoogleVertex.configure(vertex).model("model"), "vertex"],
      [GoogleVertexChat.configure(vertex).model("model"), "vertex"],
      [GoogleVertexResponses.configure(vertex).model("model"), "vertex"],
      [GoogleVertexMessages.configure(vertex).model("model"), "vertex"],
      [Anthropic.configure({ apiKey: "test" }).model("model"), "anthropic"],
      [
        AnthropicCompatible.configure({ baseURL: "https://example.test/v1", provider: "minimax" }).model("model"),
        "minimax",
      ],
      [OpenAICompatible.configure({ baseURL: "https://example.test/v1", provider: "custom" }).model("model"), "custom"],
      [
        OpenAICompatibleResponses.configure({ baseURL: "https://example.test/v1", provider: "custom" }).model("model"),
        "custom",
      ],
      [Cerebras.configure({ apiKey: "test" }).model("model"), "cerebras"],
      [Baseten.configure({ apiKey: "test" }).model("model"), "baseten"],
      [DeepSeek.configure({ apiKey: "test" }).model("model"), "deepseek"],
      [Fireworks.configure({ apiKey: "test" }).model("model"), "fireworks"],
      [DeepInfra.configure({ apiKey: "test" }).model("model"), "deepinfra"],
      [Groq.configure({ apiKey: "test" }).model("model"), "groq"],
      [TogetherAI.configure({ apiKey: "test" }).model("model"), "togetherai"],
      [CloudflareAIGateway.configure({ accountId: "account" }).model("model"), "cloudflare-ai-gateway"],
      [CloudflareWorkersAI.configure({ accountId: "account" }).model("model"), "cloudflare-workers-ai"],
      [OpenRouter.configure({ apiKey: "test" }).model("model"), "openrouter"],
      [XAI.configure({ apiKey: "test" }).chat("model"), "xai"],
      [XAI.configure({ apiKey: "test" }).responses("model"), "xai"],
    ] as const

    for (const [model, key] of providers) expect(model.route.providerMetadataKey).toBe(key)
  })

  test("preserves native Together AI and Cerebras provider and route identities", () => {
    const together = TogetherAI.configure({ apiKey: "fixture" }).model("meta-llama/Llama-3.3-70B")
    const cerebras = Cerebras.configure({ apiKey: "fixture" }).model("qwen-3-235b-a22b")

    expect(together).toMatchObject({
      provider: "togetherai",
      compatibility: { maxTokensField: "max_tokens" },
      capabilities: { tools: { strict: false } },
      route: { id: "togetherai-chat", protocol: "openai-chat" },
    })
    expect(together.route.endpoint.baseURL).toBe("https://api.together.xyz/v1")
    expect(cerebras).toMatchObject({
      provider: "cerebras",
      compatibility: { maxTokensField: "max_tokens", reasoningField: "reasoning" },
      route: { id: "cerebras-chat", protocol: "openai-chat" },
    })
    expect(cerebras.route.endpoint.baseURL).toBe("https://api.cerebras.ai/v1")
  })

  it.effect("preserves extracted providers' Chat requests and identity through custom endpoints", () =>
    Effect.gen(function* () {
      for (const provider of [Baseten, DeepSeek, Fireworks]) {
        const settings = {
          apiKey: "fixture",
          baseURL: "https://gateway.example/v1",
          reasoningEffort: "high",
        }
        const selected = provider.configure(settings).model("test-model")
        expect(selected.provider).toBe(provider.id)
        expect(selected.route.id).toBe(`${provider.id}-chat`)
        expect(selected.route.protocol).toBe("openai-chat")
        expect(selected.route.endpoint.baseURL).toBe(settings.baseURL)
        const input = {
          prompt: "Use a tool.",
          maxTokens: 48,
          tools: [ToolDefinition.make({ name: "lookup", description: "Lookup data", inputSchema: { type: "object" } })],
        }
        const native = yield* compileRequest(ai.request({ ...input, model: selected }))
        const generic = yield* compileRequest(
          ai.request({
            ...input,
            model: OpenAICompatible.configure({ ...settings, provider: provider.id }).model("test-model"),
          }),
        )
        expect(native.body).toEqual(generic.body)
      }
    }),
  )

  test("preserves native DeepInfra provider and route identity", () => {
    const deepinfra = DeepInfra.configure({ apiKey: "fixture" }).model("google/gemma-3-27b-it")
    expect(deepinfra).toMatchObject({
      provider: "deepinfra",
      compatibility: { maxTokensField: "max_tokens", reasoningField: "reasoning_content" },
      route: { id: "deepinfra-chat", protocol: "openai-chat" },
    })
    expect(deepinfra.route.endpoint.baseURL).toBe("https://api.deepinfra.com/v1/openai")
  })

  it.effect("applies native provider request defaults even with a custom gateway URL", () =>
    Effect.gen(function* () {
      const together = yield* compileRequest(
        ai.request({
          model: TogetherAI.configure({ apiKey: "fixture", baseURL: "https://gateway.example/v1" }).model("llama"),
          prompt: "Use a tool.",
          maxTokens: 32,
          tools: [
            ToolDefinition.make({ name: "lookup", description: "Look up data", inputSchema: { type: "object" } }),
          ],
          st"#;
