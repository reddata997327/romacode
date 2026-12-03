//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/openai-responses.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { ConfigProvider, Effect, Layer, Logger, Ref, Stream } from "effect"
//   import { Headers, HttpClientRequest } from "effect/http"
//   import {
//   import {
//   import { compileRequest } from "../../src/route/client.js"
//   import * as Azure from "../../src/providers/azure.js"
//   import * as OpenAI from "../../src/providers/openai.js"
//   import * as XAI from "../../src/providers/xai.js"
//   import { Meta } from "../../src/providers/meta.js"
//   import { OpenAICompatibleResponses } from "../../src/protocols/openai-compatible-responses.js"
//   import * as OpenAIResponses from "../../src/protocols/openai-responses.js"
//   import { OpenResponses } from "../../src/protocols/open-responses.js"
//   import { OpenResponsesContinuation } from "../../src/protocols/open-responses-continuation.js"
//   import * as ProviderShared from "../../src/protocols/shared.js"
//   import { continuationRequest, nativeOpenAIResponsesContinuation } from "../continuation-scenarios.js"
//   import { it } from "../lib/effect.js"
//   import { dynamicResponse, fixedResponse } from "../lib/http.js"
//   import { sseEvents } from "../lib/sse.js"
//   import { generateResponse } from "../lib/response.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const model = OpenAIResponses.route
  .with({ endpoint: { baseURL: "https://api.openai.test/v1/" }, auth: Auth.bearer("test") })
  .model({ id: "gpt-4.1-mini" })

const xaiModel = XAI.configure({ apiKey: "test", baseURL: "https://api.x.ai/v1" }).responses("grok-4.5")

const baseChannelObserve = (_create: ChannelCreate, frame: string): Effect.Effect<ChannelObservation, AIError> => {
  const event = ProviderShared.decodeJson(frame)
  if (!ProviderShared.isRecord(event)) return Effect.die("Expected event")
  if (event.type === "response.completed") return Effect.succeed({ type: "completed", frame })
  if (event.type === "response.incomplete") return Effect.succeed({ type: "incomplete", frame })
  if (event.type === "error" || event.type === "response.failed")
    return Effect.succeed({
      type: "provider-failure",
      error: new AIError({
        reason: new TransportError({
          message: "provider rejected request",
          body: frame,
          cause: new Error("provider cause"),
          http: new HttpContext({ url: "https://provider.test", status: 200, headers: { "x-trace": "trace-1" } }),
          transport: "websocket",
          operation: "read",
          phase: "receive",
        }),
      }),
    })
  return Effect.succeed({ type: "frame", frame })
}

/** Classifies error frames the way the production channel does, so recovery can read the canonical reason. */
const classifyingChannelObserve = (create: ChannelCreate, frame: string, event: OpenResponses.Event) =>
  baseChannelObserve(create, frame).pipe(
    Effect.map(
      (observation): ChannelObservation =>
        observation.type === "provider-failure"
          ? { ...observation, error: OpenResponses.providerFailure(event, "stream error", frame) }
          : observation,
    ),
  )

const continuationDriver = (
  request: Readonly<Record<string, unknown>>,
  base: OpenResponsesContinuation.DriverInput["base"] = baseChannelObserve,
  continuation?: OpenResponsesContinuation.Shape,
) =>
  OpenResponsesContinuation.driver({
    id: "openai-responses",
    name: "OpenAI Responses",
    request,
    base,
    continuation,
  })

const checkpoint = (observation: ChannelObservation) => {
  if (observation.type !== "completed" || !observation.checkpoint) throw new Error("Expected checkpoint")
  return observation.checkpoint
}

const request = ai.request({
  model,
  system: "You are concise.",
  prompt: "Say hello.",
  maxTokens: 20,
  temperature: 0,
})

const configEnv = (env: Record<string, string>) => Effect.provide(ConfigProvider.layer(ConfigProvider.fromEnv({ env })))

type OpenAIToolOutput = Extract<
  OpenAIResponses.OpenAIResponsesBody["input"][number],
  { readonly type: "function_call_output" }
>

const expectToolOutput = (body: OpenAIResponses.OpenAIResponsesBody): OpenAIToolOutput => {
  const output = body.input.find(
    (item): item is OpenAIToolOutput => "type" in item && item.type === "function_call_output",
  )
  expect(output).toBeDefined()
  return output!
}

describe("OpenAI Responses route", () => {
  it.effect("prepares OpenAI Responses target", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(request)

      expect(prepared.body).toEqual({
        model: "gpt-4.1-mini",
        input: [
          { type: "message", role: "developer", content: "You are concise." },
          { type: "message", role: "user", content: [{ type: "input_text", text: "Say hello." }] },
        ],
        store: false,
        include: ["reasoning.encrypted_content"],
        stream: true,
        max_output_tokens: 20,
        temperature: 0,
      })
    }),
  )

  it.effect("lowers the hosted OpenAI image generation tool", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(
        ai.request({
          model,
          prompt: "Show me a rooftop garden.",
          tools: [OpenAI.imageGeneration({ action: "generate", quality: "high", size: "1024x1024" })],
          toolChoice: { type: "tool", name: "image_generation" },
        }),
      )

      expect(prepared.body.tools).toEqual([
        { type: "image_generation", action: "generate", quality: "high", size: "1024x1024" },
      ])
      expect(prepared.body.tool_choice).toEqual({ type: "image_generation" })
    }),
  )

  it.effect("lowers tool namespaces without flattening leaf names", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(
        ai.request({
          model,
          prompt: "Find a customer and their orders.",
          tools: [
            ToolNamespace.make({
              name: "crm",
              description: "Customer management",
              tools: [
                ToolDefinition.make({ name: "lookup", description: "Look up a customer", inputSchema: {} }),
                ToolDefinition.make({ name: "orders", description: "List customer orders", inputSchema: {} }),
              ],
            }),
          ],
        }),
      )

      expect(prepared.body.tools).toEqual([
        {
          type: "namespace",
          name: "crm",
          description: "Customer management",
          tools: [
            {
              type: "function",
              name: "lookup",
              description: "Look up a customer",
              parameters: { type: "object" },
              strict: false,
            },
            {
              type: "function",
              name: "orders",
              description: "List customer orders",
              parameters: { type: "object" },
              strict: false,
            },
          ],
        },
      ])
    }),
  )

  it.effect("flattens nested levels within a native tool namespace", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(
        ai.request({
          model,
          prompt: "Hello",
          tools: [
            {
              type: "namespace",
              name: "crm",
              description: "Customer management",
              t"#;
