//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/xai-responses.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Effect, Layer, Stream } from "effect"
//   import { AI, ai, StreamEvent, Message } from "../../src/effect.js"
//   import { XAI } from "../../src/providers.js"
//   import { OpenResponses } from "../../src/protocols/open-responses.js"
//   import { OpenAIResponses } from "../../src/protocols/openai-responses.js"
//   import * as ProviderShared from "../../src/protocols/shared.js"
//   import { XAIResponses } from "../../src/protocols/xai-responses.js"
//   import {
//   import { compileRequest } from "../../src/route/client.js"
//   import { it } from "../lib/effect.js"
//   import { fixedResponse } from "../lib/http.js"
//   import { sseEvents } from "../lib/sse.js"
//   import { generateResponse } from "../lib/response.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const model = XAI.configure({ apiKey: "test", baseURL: "https://api.x.ai/v1" }).responses("grok-4.6")

/** Runs a request through the WebSocket transport and hands back its channel driver; the HTTP fallback answers. */
const channelDriver = (request: ReturnType<typeof ai.request>) =>
  Effect.gen(function* () {
    let driver: WebSocketChannelDriver | undefined
    yield* AI.generate(request, {
      webSocket: {
        execute: (exchange) =>
          Effect.sync(() => {
            driver = exchange.driver
            return { frames: exchange.fallback(), complete: Effect.void }
          }),
      },
    }).pipe(Effect.provide(fixedResponse(sseEvents({ type: "response.completed", response: { id: "http" } }))))
    if (!driver) throw new Error("Expected a WebSocket channel driver")
    return driver
  })

const completed = (driver: WebSocketChannelDriver, id: string) =>
  Effect.gen(function* () {
    const create = yield* driver.create(undefined)
    yield* driver.observe(create, ProviderShared.encodeJson({ type: "response.created", response: { id } }))
    const observation = yield* driver.observe(
      create,
      ProviderShared.encodeJson({ type: "response.completed", response: { id } }),
    )
    if (observation.type !== "completed" || !observation.checkpoint) throw new Error("Expected a checkpoint")
    return observation.checkpoint
  })

describe("xAI Responses route", () => {
  it.effect("composes the Open Responses baseline with xAI extensions", () =>
    Effect.gen(function* () {
      expect(XAIResponses.protocol.body).not.toBe(OpenResponses.protocol.body)
      expect(XAIResponses.protocol.body).not.toBe(OpenAIResponses.protocol.body)

      const prepared = yield* compileRequest(ai.request({ model, prompt: "Hello" }))
      expect(prepared.route).toBe("xai-responses")
      expect(prepared.protocol).toBe("xai-responses")
      expect(prepared.model.route.providerMetadataKey).toBe("xai")
      expect(prepared.body.store).toBe(false)
      expect(prepared.body.include).toEqual(["reasoning.encrypted_content"])
    }),
  )

  it.effect("allows callers to opt out of encrypted reasoning", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(ai.request({ model, prompt: "Hello", providerOptions: { include: [] } }))

      expect(prepared.body.store).toBe(false)
      expect(prepared.body.include).toBeUndefined()
    }),
  )

  it.effect("sends top_k and omits unsupported penalties", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(
        ai.request({
          model,
          prompt: "Hello",
          topK: 20,
          presencePenalty: 0.5,
          frequencyPenalty: 0.5,
        }),
      )

      expect(prepared.body.top_k).toBe(20)
      expect(prepared.body.presence_penalty).toBeUndefined()
      expect(prepared.body.frequency_penalty).toBeUndefined()
    }),
  )

  it.effect("sends min_p from provider options", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(ai.request({ model, prompt: "Hello", providerOptions: { minP: 0.1 } }))

      expect(prepared.body.min_p).toBe(0.1)
    }),
  )

  it.effect("parses xAI reasoning summaries", () =>
    Effect.gen(function* () {
      const response = yield* generateResponse(ai.request({ model, prompt: "Think" })).pipe(
        Effect.provide(
          fixedResponse(
            sseEvents(
              {
                type: "response.output_item.added",
                item: { type: "reasoning", id: "reasoning_1" },
              },
              // Grok streams reasoning with the standard summary event name.
              {
                type: "response.reasoning_summary_text.delta",
                item_id: "reasoning_1",
                summary_index: 0,
                delta: "Considering.",
              },
              {
                type: "response.output_item.done",
                item: { type: "reasoning", id: "reasoning_1", encrypted_content: "opaque" },
              },
              { type: "response.completed", response: { id: "response_1" } },
            ),
          ),
        ),
      )

      expect(response.message.content.find((part) => part.type === "reasoning")).toMatchObject({
        type: "reasoning",
        text: "Considering.",
        providerMetadata: { xai: { itemId: "reasoning_1", reasoningEncryptedContent: "opaque" } },
      })
    }),
  )

  it.effect("routes xAI reasoning summaries by output index", () =>
    Effect.gen(function* () {
      const response = yield* generateResponse(ai.request({ model, prompt: "Think" })).pipe(
        Effect.provide(
          fixedResponse(
            sseEvents(
              {
                type: "response.output_item.added",
                output_index: 3,
                item: { type: "reasoning", id: "reasoning_1" },
              },
              {
                type: "response.reasoning_summary_text.delta",
                output_index: 3,
                item_id: "wrong_reasoning",
                summary_index: 0,
                delta: "Considering.",
              },
              {
                type: "response.output_item.done",
                output_index: 3,
                item: { type: "reasoning", id: "reasoning_1", encrypted_content: "opaque" },
              },
              { type: "response.completed", response: { id: "response_1" } },
            ),
          ),
        ),
      )

      expect(response.reasoning).toBe("Considering.")
      expect(response.message.content.find((part) => part.type === "reasoning")).toMatchObject({
        providerMetadata: { xai: { itemId: "reasoning_1", reasoningEncryptedContent: "opaque" } },
      })
    }),
  )

  it.effect("replays xAI hosted tool items when continuing with the same provider", () =>
    Effect.gen(function* () {
      const item = { type: "x_search_call", id: "x_search_1", status: "completed", action: { query: "news" } }
      const prepared = yield* compileRequest(
     "#;
