//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/compile.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Effect, Ref, Schema } from "effect"
//   import { HttpClientRequest, HttpClientResponse } from "effect/http"
//   import { AI, ai, Message, ToolCallPart, ToolDefinition, ToolNamespace, TextPart } from "../src/effect.js"
//   import {
//   import { Auth } from "../src/route.js"
//   import { compileRequest } from "../src/route/client.js"
//   import { mergeProviderOptions } from "../src/schema/index.js"
//   import { it } from "./lib/effect.js"
//   import { dynamicResponse } from "./lib/http.js"
//   import { deltaChunk } from "./lib/openai-chunks.js"
//   import { sseEvents } from "./lib/sse.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const TargetJson = Schema.fromJsonString(Schema.Unknown)
const decodeJson = Schema.decodeUnknownSync(TargetJson)

describe("request option precedence", () => {
  test("deep-merges provider option records and replaces arrays, primitives, and null", () => {
    const merged = mergeProviderOptions(
      {
        include: ["route"],
        metadata: { route: true, shared: "route" },
        nullable: "route",
        primitive: "route",
      },
      {
        include: ["model"],
        metadata: { model: true, shared: "model" },
        nullable: null,
        primitive: "model",
      },
      { metadata: { request: true }, primitive: false },
    )

    expect(merged).toEqual({
      include: ["model"],
      metadata: { route: true, model: true, request: true, shared: "model" },
      nullable: null,
      primitive: false,
    })
  })

  it.effect("compiles bodies with route defaults, model defaults, and call options in order", () =>
    Effect.gen(function* () {
      const route = OpenAIChat.route.with({
        endpoint: { baseURL: "https://api.openai.test/v1/" },
        auth: Auth.bearer("test"),
        maxTokens: 10,
        temperature: 1,
        stop: ["route"],
        providerOptions: { store: false, reasoningEffort: "low" },
      })
      const model = route.model({
        id: "gpt-4o-mini",
        options: {
          maxTokens: 20,
          temperature: 0.5,
          frequencyPenalty: 0.25,
          stop: ["model"],
          providerOptions: { reasoningEffort: "medium" },
        },
      })
      const prepared = yield* compileRequest(
        ai.request({
          model,
          prompt: "Say hello.",
          maxTokens: 30,
          topP: 0.9,
          stop: ["request"],
          providerOptions: { store: true },
        }),
      )

      expect(prepared.body).toMatchObject({
        model: "gpt-4o-mini",
        stream: true,
        max_completion_tokens: 30,
        temperature: 0.5,
        top_p: 0.9,
        frequency_penalty: 0.25,
        store: true,
        reasoning_effort: "medium",
      })
      expect(prepared.body.stop).toEqual(["request"])
    }),
  )

  it.effect("keeps the last tool definition for duplicate names", () =>
    Effect.gen(function* () {
      const request = ai.request({
        model: OpenAIChat.route.model({ id: "gpt-4o-mini" }),
        prompt: "Use a tool.",
      })
      const prepared = yield* compileRequest({
        ...request,
        tools: [
          ToolDefinition.make({ name: "lookup", description: "old", inputSchema: { type: "object" } }),
          ToolDefinition.make({ name: "search", description: "search", inputSchema: { type: "object" } }),
          ToolDefinition.make({ name: "lookup", description: "new", inputSchema: { type: "object" } }),
        ],
      })

      expect(prepared.body.tools).toEqual([
        {
          type: "function",
          function: { name: "lookup", description: "new", parameters: { type: "object" }, strict: false },
        },
        {
          type: "function",
          function: { name: "search", description: "search", parameters: { type: "object" }, strict: false },
        },
      ])
    }),
  )

  it.effect("deduplicates tools within each namespace", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(
        ai.request({
          model: OpenAIResponses.route.model({ id: "gpt-5.4" }),
          prompt: "Hello",
          tools: [
            ToolDefinition.make({ name: "crm", description: "Top-level CRM tool", inputSchema: {} }),
            ToolNamespace.make({
              name: "crm",
              description: "CRM tools",
              tools: [
                ToolDefinition.make({ name: "lookup", description: "old", inputSchema: {} }),
                ToolDefinition.make({ name: "search", description: "search", inputSchema: {} }),
                ToolDefinition.make({ name: "lookup", description: "new", inputSchema: {} }),
              ],
            }),
            ToolNamespace.make({
              name: "support",
              description: "Support tools",
              tools: [ToolDefinition.make({ name: "lookup", description: "support", inputSchema: {} })],
            }),
          ],
        }),
      )

      expect(prepared.body.tools).toEqual([
        {
          type: "function",
          name: "crm",
          description: "Top-level CRM tool",
          parameters: { type: "object" },
          strict: false,
        },
        {
          type: "namespace",
          name: "crm",
          description: "CRM tools",
          tools: [
            { type: "function", name: "lookup", description: "new", parameters: { type: "object" }, strict: false },
            { type: "function", name: "search", description: "search", parameters: { type: "object" }, strict: false },
          ],
        },
        {
          type: "namespace",
          name: "support",
          description: "Support tools",
          tools: [
            { type: "function", name: "lookup", description: "support", parameters: { type: "object" }, strict: false },
          ],
        },
      ])
    }),
  )

  it.effect("forces a namespaced tool under its flattened name on flat protocols", () =>
    Effect.forEach(
      [
        AnthropicMessages,
        BedrockConverse,
        CohereChat,
        Gemini,
        GoogleInteractions,
        MistralChat,
        OpenAIChat,
        OpenAICompatibleResponses,
      ],
      (protocol) =>
        Effect.gen(function* () {
          const prepared = yield* compileRequest(
            ai.request({
              model: protocol.route
                .with({
                  provider: protocol.route.provider ?? "custom",
                  endpoint: { baseURL: protocol.route.endpoint.baseURL ?? "https://example.invalid/v1" },
                  auth: Auth.bearer("unused"),
                })
                .model({ id: "test-model" }),
              prompt: "Look up a customer",
        "#;
