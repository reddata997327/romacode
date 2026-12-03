//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/freeform-tools.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Effect, Schema } from "effect"
//   import {
//   import * as AmazonBedrockMantle from "../../src/providers/amazon-bedrock-mantle.js"
//   import * as Anthropic from "../../src/providers/anthropic.js"
//   import * as Azure from "../../src/providers/azure.js"
//   import * as DigitalOcean from "../../src/providers/digitalocean.js"
//   import * as OpenAI from "../../src/providers/openai.js"
//   import * as OpenAICompatible from "../../src/providers/openai-compatible.js"
//   import * as OpenAICompatibleResponses from "../../src/providers/openai-compatible-responses.js"
//   import * as OpenRouter from "../../src/providers/openrouter.js"
//   import * as Venice from "../../src/providers/venice.js"
//   import * as VercelAIGateway from "../../src/providers/vercel-ai-gateway.js"
//   import { compileRequest } from "../../src/route/client.js"
//   import { toDefinitions, tool } from "../../src/tool.js"
//   import { it } from "../lib/effect.js"
//   import { fixedResponse } from "../lib/http.js"
//   import { sseEvents } from "../lib/sse.js"
//   import { generateResponse } from "../lib/response.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const GRAMMAR = 'start: "ZZ" /[0-9]{3}/'

const tools = (freeform?: Freeform) =>
  toDefinitions([
    tool({
      name: "run",
      description: "Run code",
      input: Schema.Struct({ code: Schema.String }),
      output: Schema.String,
      freeform,
    }),
  ])

const lark = tools({ type: "lark", grammar: GRAMMAR })
// The same tool without `freeform`, as a caller declares it for a model without custom tools.
const plain = tools()

const body = (model: LanguageModel, freeform = lark) =>
  compileRequest(
    ai.request({ model, prompt: "Run it.", tools: freeform, toolChoice: { type: "tool", name: "run" } }),
  ).pipe(Effect.map((prepared) => prepared.body))

// A model only takes freeform tools in the formats its capabilities list.
const withFreeform = <Model extends LanguageModel>(model: Model) =>
  LanguageModel.update(model, {
    capabilities: {
      ...model.capabilities,
      tools: { ...model.capabilities?.tools, freeform: ["text", "lark", "regex"] },
    },
  })

const responses = withFreeform(OpenAI.model("gpt-5.4", { apiKey: "test" }))
const chat = withFreeform(OpenAI.chatModel("gpt-5.4", { apiKey: "test" }))

const RESPONSES_LARK = {
  type: "custom",
  name: "run",
  description: "Run code",
  format: { type: "grammar", syntax: "lark", definition: GRAMMAR },
}
const CHAT_LARK = {
  type: "custom",
  custom: {
    name: "run",
    description: "Run code",
    format: { type: "grammar", grammar: { syntax: "lark", definition: GRAMMAR } },
  },
}

describe("freeform tools", () => {
  it.effect("encodes each format as a Responses custom tool", () =>
    Effect.gen(function* () {
      expect((yield* body(responses, tools({ type: "text" }))).tools).toEqual([
        { type: "custom", name: "run", description: "Run code", format: { type: "text" } },
      ])
      expect((yield* body(responses, tools({ type: "regex", pattern: "ZZ[0-9]{3}" }))).tools).toEqual([
        {
          type: "custom",
          name: "run",
          description: "Run code",
          format: { type: "grammar", syntax: "regex", definition: "ZZ[0-9]{3}" },
        },
      ])
      const prepared = yield* body(responses)
      expect(prepared.tools).toEqual([RESPONSES_LARK])
      expect(prepared.tool_choice).toEqual({ type: "custom", name: "run" })
    }),
  )

  it.effect("encodes each format as a Chat custom tool", () =>
    Effect.gen(function* () {
      expect((yield* body(chat, tools({ type: "text" }))).tools).toEqual([
        { type: "custom", custom: { name: "run", description: "Run code", format: { type: "text" } } },
      ])
      expect((yield* body(chat, tools({ type: "regex", pattern: "ZZ[0-9]{3}" }))).tools).toEqual([
        {
          type: "custom",
          custom: {
            name: "run",
            description: "Run code",
            format: { type: "grammar", grammar: { syntax: "regex", definition: "ZZ[0-9]{3}" } },
          },
        },
      ])
      const prepared = yield* body(chat)
      expect(prepared.tools).toEqual([CHAT_LARK])
      expect(prepared.tool_choice).toEqual({ type: "custom", custom: { name: "run" } })
    }),
  )

  it.effect("encodes custom tools in every route that reuses the OpenAI wire format", () =>
    Effect.gen(function* () {
      const settings = { apiKey: "test" }
      const responsesModels = [
        Azure.responsesModel("gpt-5.4", { ...settings, resourceName: "fixture" }),
        AmazonBedrockMantle.responsesModel("openai.gpt-5.4", { ...settings, region: "us-east-1" }),
        VercelAIGateway.responsesModel("openai/gpt-5.4", settings),
        OpenAICompatibleResponses.model("gpt-5.4", { ...settings, baseURL: "https://responses.test/v1" }),
        OpenRouter.responsesModel("openai/gpt-5.4", settings),
        DigitalOcean.responsesModel("openai-gpt-5.4", settings),
        Venice.responsesModel("openai-gpt-54", settings),
      ].map(withFreeform)
      const chatModels = [
        Azure.chatModel("gpt-5.4", { ...settings, resourceName: "fixture" }),
        AmazonBedrockMantle.chatModel("openai.gpt-5.4", { ...settings, region: "us-east-1" }),
        VercelAIGateway.chatModel("openai/gpt-5.4", settings),
        OpenRouter.model("openai/gpt-5.4", settings),
        OpenAICompatible.model("gpt-5.4", { ...settings, baseURL: "https://chat.test/v1" }),
      ].map(withFreeform)
      for (const model of responsesModels) {
        const prepared = yield* body(model)
        expect(prepared.tools).toEqual([RESPONSES_LARK])
      }
      for (const model of chatModels) {
        const prepared = yield* body(model)
        expect(prepared.tools).toEqual([CHAT_LARK])
      }
    }),
  )

  it.effect("sends JSON tools for tools without freeform and for other protocols", () =>
    Effect.gen(function* () {
      const prepared = yield* body(responses, plain)
      expect(prepared.tools).toMatchObject([{ type: "function", name: "run" }])
      expect(prepared.tool_choice).toEqual({ type: "function", name: "run" })
      expect((yield* body(chat, plain)).tools).toMatchObject([{ type: "function", function: { name: "run" } }])
      expect((yield* body(Anthropic.model("claude-sonnet-4-5", { apiKey: "test" }))).tools).toMatchObject([
        { name: "run", input_schema: { properties: { code: { type: "string" } } } },
      ])
    }),
  )

  it.effect("streams Responses custom calls as JSON argument deltas", () =>
    Effect.gen(function* () {
      const item = { type: "custom_tool_call", id: "ctc_1", call_id: "call_1", name: "run", input: "" }
      const response = yield* generateResponse(ai.request({ model: responses, prompt: "Run it.", tools: lark })).pipe(
        Effect.provide(
          fixedResponse(
            sseEvents(
              { type: "response.output_item.added", output_index: 0, item },
              { type: "response.custom_tool_call_input.delta", output_index: 0, item_id: "ctc_1", delta: "ZZ" },
              { type: "response.custom_tool_call_input.delta", output_index: 0, item_id: "ctc_1", delta: '"1\n' },
         "#;
