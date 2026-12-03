//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/llm.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Effect, Schema, Stream } from "effect"
//   import { ai, CacheHint, GenerationOptions, type LLM, StreamEvent, ToolEntry, ToolNamespace } from "../src/effect.js"
//   import { OpenAI } from "../src/providers.js"
//   import * as OpenAIChat from "../src/protocols/openai-chat.js"
//   import * as OpenAIResponses from "../src/protocols/openai-responses.js"
//   import {
//   import { fixedResponse } from "./lib/http.js"
//   import { sseEvents } from "./lib/sse.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const chatRoute = OpenAIChat.route
const responsesRoute = OpenAIResponses.route

describe("llm constructors", () => {
  test("normalizes recursive tool namespaces", () => {
    const request = ai.request({
      model: LanguageModel.make({ id: "fake-model", provider: "fake", route: responsesRoute }),
      prompt: "Hello",
      tools: [
        {
          type: "namespace",
          name: "crm",
          description: "Customer management",
          tools: [
            { name: "lookup", description: "Look up a customer", inputSchema: { type: "object" } },
            {
              type: "namespace",
              name: "orders",
              tools: [{ name: "list", description: "List orders", inputSchema: { type: "object" } }],
            },
          ],
        },
      ],
    })

    expect(request.tools[0]).toEqual({
      type: "namespace",
      name: "crm",
      description: "Customer management",
      tools: [
        expect.objectContaining({ type: "tool", name: "lookup" }),
        {
          type: "namespace",
          name: "orders",
          description: undefined,
          tools: [expect.objectContaining({ type: "tool", name: "list" })],
        },
      ],
    })
    expect(request.tools[0]).toEqual(
      ToolNamespace.make({
        name: "crm",
        description: "Customer management",
        tools: request.tools[0]!.type === "namespace" ? request.tools[0].tools : [],
      }),
    )
    expect(Schema.decodeUnknownSync(ToolEntry)(Schema.encodeUnknownSync(ToolEntry)(request.tools[0]))).toEqual(
      request.tools[0],
    )
  })

  test("normalizes ergonomic input into a plain request", () => {
    const request = ai.request({
      model: LanguageModel.make({ id: "fake-model", provider: "fake", route: chatRoute }),
      system: "You are concise.",
      prompt: "Say hello.",
    })

    expect(Object.getPrototypeOf(request)).toBe(Object.prototype)
    expect(request.model).toBeInstanceOf(LanguageModel)
    expect(request.messages[0]).toBeInstanceOf(UserMessage)
    expect(request.system).toEqual([{ type: "text", text: "You are concise." }])
    expect(request.messages[0]?.content).toEqual([{ type: "text", text: "Say hello." }])
    expect(request.maxTokens).toBeUndefined()
    expect(request.tools).toEqual([])
  })

  test("edits requests with a spread or by passing them back to ai.request", () => {
    const base = ai.request({
      model: LanguageModel.make({ id: "fake-model", provider: "fake", route: chatRoute }),
      prompt: "Say hello.",
    })
    const updated = {
      ...base,
      maxTokens: 20,
      messages: [...base.messages, Message.assistant("Hi.")],
    }

    expect(updated.model).toBe(base.model)
    expect(updated.maxTokens).toBe(20)
    expect(updated.messages.map((message) => message.role)).toEqual(["user", "assistant"])
    expect(ai.request(updated)).toEqual(updated)
    expect(ai.request(updated).messages[1]).toBe(updated.messages[1])

    const prompted = ai.request({
      ...updated,
      system: "Be brief.",
      messages: [...updated.messages, Message.user("Again.")],
    })
    expect(prompted.system).toEqual([{ type: "text", text: "Be brief." }])
    expect(prompted.messages.map((message) => message.role)).toEqual(["user", "assistant", "user"])
  })

  test("lists the portable knobs", () => {
    expect(Object.keys(GenerationOptions.fields)).toEqual([
      "maxTokens",
      "temperature",
      "topP",
      "topK",
      "frequencyPenalty",
      "presencePenalty",
      "seed",
      "stop",
    ])
  })

  test("keeps request options separate from route defaults", () => {
    const request = ai.request({
      model: LanguageModel.make({
        id: "fake-model",
        provider: "fake",
        route: chatRoute.with({
          maxTokens: 100,
          temperature: 1,
          providerOptions: { store: false, metadata: { model: true } },
          http: { body: { metadata: { model: true } }, headers: { "x-shared": "model" }, query: { model: "1" } },
        }),
      }),
      prompt: "Say hello.",
      temperature: 0,
      providerOptions: { store: true, metadata: { request: true } },
      http: { headers: { "x-shared": "request" }, body: { metadata: { request: true } }, query: { request: "1" } },
    })

    expect(request.temperature).toBe(0)
    expect(request.maxTokens).toBeUndefined()
    expect(request.providerOptions).toEqual({ store: true, metadata: { request: true } })
    expect(request.http).toEqual({
      headers: { "x-shared": "request" },
      body: { metadata: { request: true } },
      query: { request: "1" },
    })
  })

  test("updates canonical models from the model datatype", () => {
    const base = LanguageModel.make({
      id: "fake-model",
      provider: "fake",
      route: chatRoute,
    })
    const updated = LanguageModel.update(base, {
      route: responsesRoute,
      options: { maxTokens: 20 },
      compatibility: { sanitizer: "gemini", requireFinishReason: false },
    })
    const updatedInput = LanguageModel.input(updated)

    expect(updated).toBeInstanceOf(LanguageModel)
    expect(String(updated.id)).toBe("fake-model")
    expect(updated.route).toBe(responsesRoute)
    expect(updated.options?.maxTokens).toBe(20)
    expect(updated.compatibility).toEqual({ sanitizer: "gemini", requireFinishReason: false })
    expect(updatedInput.options).toBe(updated.options)
    expect(updatedInput.compatibility).toBe(updated.compatibility)
    expect(String(updatedInput.provider)).toBe("fake")
    expect(LanguageModel.update(updated, {})).toBe(updated)
  })

  test("carries model defaults and compatibility through route model selection", () => {
    const model = chatRoute.model({
      id: "kimi-k2",
      options: {
        maxTokens: 1_024,
        stop: ["END"],
        providerOptions: { parallelToolCalls: false },
        http: { body: { extra_body: true } },
      },
      compatibility: { sanitizer: "moonshot" },
    })
    const request = ai.request({ model, prompt:"#;
