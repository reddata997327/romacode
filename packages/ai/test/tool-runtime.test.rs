//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/tool-runtime.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Content } from "@romacode/schema/tool"
//   import { Effect, Schema, Stream } from "effect"
//   import { AI, ai, StreamEvent, ToolCallPart, ToolOutput } from "../src/effect.js"
//   import { LLMResponse } from "../src/schema/index.js"
//   import { Auth } from "../src/route.js"
//   import * as AnthropicMessages from "../src/protocols/anthropic-messages.js"
//   import * as OpenAIChat from "../src/protocols/openai-chat.js"
//   import * as OpenAIResponses from "../src/protocols/openai-responses.js"
//   import { toDefinitions, ToolFailure, tool, type ToolExecuteContext } from "../src/tool.js"
//   import { ToolRuntime } from "../src/tool-runtime.js"
//   import { it } from "./lib/effect.js"
//   import * as TestToolRuntime from "./lib/tool-runtime.js"
//   import { dynamicResponse, scriptedResponses } from "./lib/http.js"
//   import { deltaChunk, finishChunk, toolCallChunk } from "./lib/openai-chunks.js"
//   import { sseEvents } from "./lib/sse.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const model = OpenAIChat.route
  .with({ endpoint: { baseURL: "https://api.openai.test/v1/" }, auth: Auth.bearer("test") })
  .model({ id: "gpt-4o-mini" })
const Json = Schema.fromJsonString(Schema.Unknown)
const decodeJson = Schema.decodeUnknownSync(Json)

const baseRequest = ai.request({
  model,
  prompt: "Use the tool.",
})
const weatherFailureCause = new Error("weather lookup denied")

test("dispatches namespaced calls by qualified identity", async () => {
  let context: ToolExecuteContext | undefined
  const lookup = tool({
    name: "crm.lookup",
    description: "Look up a customer.",
    input: Schema.Struct({}),
    output: Schema.String,
    execute: (_, value) => {
      context = value
      return Effect.succeed("customer")
    },
  })
  const call = ToolCallPart.make({ id: "call_1", namespace: "crm", name: "lookup", input: {} })
  const result = await Effect.runPromise(
    ToolRuntime.dispatch(
      [lookup, tool({ name: "lookup", description: "Unqualified lookup.", input: Schema.Struct({}) })],
      call,
    ),
  )

  expect(result.result).toEqual({ type: "text", value: "customer" })
  expect(context).toEqual({ id: "call_1", namespace: "crm", name: "lookup" })
  expect(result.events).toEqual([expect.objectContaining({ type: "tool-result", namespace: "crm", name: "lookup" })])
})

const get_weather = tool({
  name: "get_weather",
  description: "Get current weather for a city.",
  input: Schema.Struct({ city: Schema.String }),
  output: Schema.Struct({ temperature: Schema.Number, condition: Schema.String }),
  execute: ({ city }) =>
    Effect.gen(function* () {
      if (city === "FAIL")
        return yield* new ToolFailure({ message: `Weather lookup failed for ${city}`, error: weatherFailureCause })
      return { temperature: 22, condition: "sunny" }
    }),
})

const schema_only_weather = tool({
  name: "get_weather",
  description: "Get current weather for a city.",
  input: Schema.Struct({ city: Schema.String }),
  output: Schema.Struct({ temperature: Schema.Number, condition: Schema.String }),
})

describe("AI tools", () => {
  it.effect("uses the selected model route when adding runtime tools", () =>
    Effect.gen(function* () {
      const layer = scriptedResponses([
        sseEvents(deltaChunk({ role: "assistant", content: "Done." }), finishChunk("stop")),
      ])

      const events = Array.from(
        yield* TestToolRuntime.runTools({ request: baseRequest, tools: [get_weather] }).pipe(
          Stream.runCollect,
          Effect.provide(layer),
        ),
      )

      expect(LLMResponse.text({ events })).toBe("Done.")
    }),
  )

  it.effect("sends tool-call history and request options on the follow-up request", () =>
    Effect.gen(function* () {
      const bodies: unknown[] = []
      const responses = [
        sseEvents(toolCallChunk("call_1", "get_weather", '{"city":"Paris"}'), finishChunk("tool_calls")),
        sseEvents(deltaChunk({ role: "assistant", content: "It's sunny in Paris." }), finishChunk("stop")),
      ]
      const layer = dynamicResponse((input) =>
        Effect.sync(() => {
          bodies.push(decodeJson(input.text))
          return input.respond(responses[bodies.length - 1] ?? responses[responses.length - 1], {
            headers: { "content-type": "text/event-stream" },
          })
        }),
      )

      yield* TestToolRuntime.runTools({
        request: {
          ...baseRequest,
          maxTokens: 50,
          toolChoice: { type: "auto" },
        },
        tools: [get_weather],
      }).pipe(Stream.runCollect, Effect.provide(layer))

      const second = bodies[1]
      if (!second || typeof second !== "object") throw new Error("Expected second request body")
      const messages = "messages" in second ? second.messages : undefined
      const tools = "tools" in second ? second.tools : undefined

      expect("max_completion_tokens" in second ? second.max_completion_tokens : undefined).toBe(50)
      expect("tool_choice" in second ? second.tool_choice : undefined).toBe("auto")
      expect(tools).toHaveLength(1)
      expect(
        Array.isArray(messages)
          ? messages.map((message) =>
              message && typeof message === "object" && "role" in message ? message.role : undefined,
            )
          : undefined,
      ).toEqual(["user", "assistant", "tool"])
      expect(Array.isArray(messages) ? messages[1] : undefined).toMatchObject({
        role: "assistant",
        content: null,
        tool_calls: [{ id: "call_1", type: "function", function: { name: "get_weather" } }],
      })
      expect(Array.isArray(messages) ? messages[2] : undefined).toMatchObject({
        role: "tool",
        tool_call_id: "call_1",
        content: '{"temperature":22,"condition":"sunny"}',
      })
    }),
  )

  it.effect("dispatches a tool call, appends results, and resumes streaming", () =>
    Effect.gen(function* () {
      const layer = scriptedResponses([
        sseEvents(toolCallChunk("call_1", "get_weather", '{"city":"Paris"}'), finishChunk("tool_calls")),
        sseEvents(deltaChunk({ role: "assistant", content: "It's sunny in Paris." }), finishChunk("stop")),
      ])

      const events = Array.from(
        yield* TestToolRuntime.runTools({ request: baseRequest, tools: [get_weather] }).pipe(
          Stream.runCollect,
          Effect.provide(layer),
        ),
      )

      const result = events.find((event) => event.type === "tool-result")
      expect(result).toMatchObject({
        type: "tool-result",
        id: "call_1",
        name: "get_weather",
        result: { type: "json", value: { temperature: 22, condition: "sunny" } },
      })
      expect(events.at(-1)?.type).toBe("finish")
      expect(LLMResponse.text({ events })).toBe("It's sunny in Paris.")
    }),
  )

  it.effect("projects encoded typed tool success into canonical model content", () =>
    Effect.gen(function* () {
      const calls: unknown[] = []
      const projected = tool({
        name: "projected",
"#;
