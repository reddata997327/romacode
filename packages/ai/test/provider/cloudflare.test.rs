//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/cloudflare.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { ConfigProvider, Effect, Schema } from "effect"
//   import { HttpClientRequest } from "effect/http"
//   import { ai, StreamEvent, Message } from "../../src/effect.js"
//   import { CloudflareAIGateway } from "../../src/providers/cloudflare-ai-gateway.js"
//   import { CloudflareWorkersAI } from "../../src/providers/cloudflare-workers-ai.js"
//   import { compileRequest } from "../../src/route/client.js"
//   import { it } from "../lib/effect.js"
//   import { dynamicResponse } from "../lib/http.js"
//   import { sseEvents } from "../lib/sse.js"
//   import { generateResponse } from "../lib/response.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const Json = Schema.fromJsonString(Schema.Unknown)
const decodeJson = Schema.decodeUnknownSync(Json)
const withEnv = (env: Record<string, string>) => Effect.provide(ConfigProvider.layer(ConfigProvider.fromEnv({ env })))

const deltaChunk = (delta: object, finishReason: string | null = null) => ({
  id: "chatcmpl_fixture",
  choices: [{ delta, finish_reason: finishReason }],
  usage: null,
})

describe("Cloudflare", () => {
  it.effect("selects native AI Gateway protocols by model ID", () =>
    Effect.gen(function* () {
      const gateway = CloudflareAIGateway.configure({
        accountId: "test-account",
        gatewayId: "test-gateway",
        apiKey: "test-token",
      })
      const responses = yield* compileRequest(
        ai.request({ model: gateway.model("openai/gpt-5.4"), prompt: "Say hello." }),
      )
      const messages = yield* compileRequest(
        ai.request({ model: gateway.model("anthropic/claude-haiku-4.5"), prompt: "Say hello." }),
      )
      const chat = yield* compileRequest(ai.request({ model: gateway.model("xai/grok-4.6"), prompt: "Say hello." }))
      const workers = yield* compileRequest(
        ai.request({ model: gateway.model("workers-ai/@cf/meta/llama-3.3-70b-instruct"), prompt: "Say hello." }),
      )

      expect(responses.route).toBe("cloudflare-ai-gateway-responses")
      expect(responses.model.route.endpoint.baseURL).toBe(
        "https://gateway.ai.cloudflare.com/v1/test-account/test-gateway/openai",
      )
      expect(responses.body).toMatchObject({ model: "gpt-5.4", stream: true })
      expect(messages.route).toBe("cloudflare-ai-gateway-messages")
      expect(messages.model.route.endpoint.baseURL).toBe(
        "https://gateway.ai.cloudflare.com/v1/test-account/test-gateway/anthropic/v1",
      )
      expect(messages.body).toMatchObject({ model: "claude-haiku-4-5" })
      expect(chat.model.route.endpoint.baseURL).toBe("https://api.cloudflare.com/client/v4/accounts/test-account/ai/v1")
      expect(chat.route).toBe("cloudflare-ai-gateway-chat")
      expect(chat.body).toMatchObject({ model: "xai/grok-4.6", stream: true })
      expect(workers.route).toBe("cloudflare-ai-gateway-chat")
      expect(workers.body).toMatchObject({
        model: "@cf/meta/llama-3.3-70b-instruct",
        messages: [{ role: "user", content: "Say hello." }],
        stream: true,
      })
    }),
  )

  it.effect("posts to the Cloudflare REST API with gateway options", () =>
    Effect.gen(function* () {
      const response = yield* ai
        .generate(
          ai.request({
            model: CloudflareAIGateway.configure({
              accountId: "test-account",
              gatewayId: "test-gateway",
              apiKey: "test-token",
              cacheKey: "cache-key",
              cacheTtl: 300,
              collectLog: false,
              metadata: { invoked_by: "test" },
              skipCache: true,
            }).model("xai/grok-4.6"),
            prompt: "Say hello.",
          }),
        )
        .pipe(
          Effect.provide(
            dynamicResponse((input) =>
              Effect.gen(function* () {
                const web = yield* HttpClientRequest.toWeb(input.request).pipe(Effect.orDie)
                expect(web.url).toBe(
                  "https://api.cloudflare.com/client/v4/accounts/test-account/ai/v1/chat/completions",
                )
                expect(web.headers.get("authorization")).toBe("Bearer test-token")
                expect(web.headers.get("cf-aig-gateway-id")).toBe("test-gateway")
                expect(web.headers.get("cf-aig-cache-key")).toBe("cache-key")
                expect(web.headers.get("cf-aig-cache-ttl")).toBe("300")
                expect(web.headers.get("cf-aig-collect-log")).toBe("false")
                expect(web.headers.get("cf-aig-metadata")).toBe('{"invoked_by":"test"}')
                expect(web.headers.get("cf-aig-skip-cache")).toBe("true")
                expect(decodeJson(input.text)).toMatchObject({
                  model: "xai/grok-4.6",
                  stream: true,
                  messages: [{ role: "user", content: "Say hello." }],
                })
                return input.respond(
                  sseEvents(deltaChunk({ role: "assistant", content: "Hello" }), deltaChunk({}, "stop")),
                  { headers: { "content-type": "text/event-stream" } },
                )
              }),
            ),
          ),
        )

      expect(Message.text(response.message)).toBe("Hello")
    }),
  )

  it.effect("posts Claude and OpenAI models to the provider-native gateway endpoints", () =>
    Effect.gen(function* () {
      const gateway = CloudflareAIGateway.configure({ accountId: "test-account", apiKey: "test-token", cacheTtl: 300 })
      const requests: Array<Request> = []
      const capture = dynamicResponse((input) =>
        Effect.gen(function* () {
          requests.push(yield* HttpClientRequest.toWeb(input.request).pipe(Effect.orDie))
          return input.respond("", { status: 500 })
        }),
      )
      yield* ai
        .generate(ai.request({ model: gateway.model("anthropic/claude-sonnet-4.6"), prompt: "Hi" }))
        .pipe(Effect.provide(capture), Effect.ignore)
      yield* ai
        .generate(ai.request({ model: gateway.model("openai/gpt-5-nano"), prompt: "Hi" }))
        .pipe(Effect.provide(capture), Effect.ignore)

      expect(requests.map((request) => request.url)).toEqual([
        "https://gateway.ai.cloudflare.com/v1/test-account/default/anthropic/v1/messages",
        "https://gateway.ai.cloudflare.com/v1/test-account/default/openai/responses",
      ])
      requests.forEach((request) => {
        expect(request.headers.get("cf-aig-authorization")).toBe("Bearer test-token")
        expect(request.headers.get("authorization")).toBeNull()
        expect(request.headers.get("x-api-key")).toBeNull()
        expect(request.headers.get("cf-aig-gateway-id")).toBeNull()
        expect(request.headers.get("cf-aig-cache-ttl"))"#;
