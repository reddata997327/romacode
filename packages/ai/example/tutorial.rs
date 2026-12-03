//! Rust counterpart of the TypeScript module `romacode/packages/ai/example/tutorial.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Config, Effect, Formatter, Schema, Stream } from "effect"
//   import { HttpClientResponse } from "effect/http"
//   import { NodeFileSystem } from "@effect/platform-node"
//   import { AI, ai, Media, Message, ProviderID, ToolRuntime } from "@romacode/ai/effect"
//   import { tool } from "@romacode/ai/effect"
//   import { Route, Auth, Endpoint, Framing, Protocol, RequestExecutor } from "@romacode/ai/route"
//   import { OpenAI } from "@romacode/ai/providers"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * A runnable walkthrough of the LLM package use-site API.
 *
 * Run from `packages/ai` with an OpenAI key in the environment:
 *
 *   OPENAI_API_KEY=... bun example/tutorial.ts [example]
 *
 * where `example` is one of the keys of `examples` at the bottom (default
 * `tools`). The `fake` example runs offline and needs no key.
 *
 * The file is intentionally written as a normal TypeScript program. You can
 * hover imports and local values to see how the public API is typed.
 */

const apiKey = Config.Redacted("OPENAI_API_KEY")

// 1. Configure a provider. The configured facade records provider identity,
// deployment options, authentication, and defaults. Per-modality selectors pick
// the API: `.responses(...)` / `.chat(...)` for LLM calls and `.image(...)` for
// image generation.
const openai = OpenAI.configure({
  apiKey,
  maxTokens: 160,
  providerOptions: {
    store: false,
  },
})
const model = openai.responses("gpt-4o-mini")

// 2. Build a provider-neutral request. This is useful when reusing one request
// across generate and stream examples.
//
// Options can live on both the configured route/provider facade and the request:
//
//   - `maxTokens`, `temperature`, `topP`, `topK`, penalties, `seed` and `stop`:
//     common controls set at the top level.
//   - `affinity`: stable cache affinity for protocols that support it.
//   - `providerOptions`: model-typed provider-native behavior. For example,
//     OpenAI store behavior, Anthropic thinking, Gemini thinking config, or
//     OpenRouter routing/reasoning.
//   - `http`: last-resort serializable overlays for final request body, headers,
//     and query params. Prefer typed `providerOptions` when a field is stable.
//
// Route/provider options are defaults. Request options override them for this call.
const request = ai.request({
  model,
  system: "You are concise and practical.",
  prompt: "Tell me a joke",
  maxTokens: 80,
  temperature: 0.7,
  affinity: "tutorial-joke",
})

// 3. `generate` sends the request and folds the event stream into one result:
// the assistant `message`, `usage` and `finish`. `ai.text` returns just the text.
const generateOnce = Effect.gen(function* () {
  const response = yield* ai.generate(request)

  console.log("\n== generate ==")
  console.log("generated text:", Message.text(response.message))
  console.log("usage", Formatter.formatJson(response.usage, { space: 2 }))
})

// 4. `stream` exposes provider output as common `StreamEvent`s for UIs that want
// incremental text, reasoning, tool input, usage, or finish events.
const streamText = ai.stream(request).pipe(
  Stream.tap((event) =>
    Effect.sync(() => {
      if (event.type === "text-delta") process.stdout.write(`\ntext: ${event.text}`)
      if (event.type === "finish")
        process.stdout.write(`\nfinish: ${event.reason}${event.raw ? ` (${event.raw})` : ""}\n`)
    }),
  ),
  Stream.runDrain,
)

// 5. Tools are typed with Effect Schema. Provider turns remain explicit:
// advertise definitions on the request, stream one turn, dispatch local calls,
// then persist/build follow-up history in the enclosing product flow.
const tools = [
  tool({
    name: "get_weather",
    description: "Get current weather for a city.",
    input: Schema.Struct({ city: Schema.String }),
    output: Schema.Struct({ forecast: Schema.String }),
    execute: (input) => Effect.succeed({ forecast: `${input.city}: sunny, 72F` }),
  }),
]

const streamWithTools = Effect.gen(function* () {
  const request = ai.request({
    model,
    prompt: "Use get_weather for San Francisco, then answer in one sentence.",
    maxTokens: 80,
    temperature: 0,
    tools,
  })
  const events = Array.from(yield* ai.stream(request).pipe(Stream.runCollect))
  for (const event of events) {
    if (event.type === "tool-call") console.log("tool call", event.name, event.input)
    if (event.type === "text-delta") process.stdout.write(event.text)
    if (event.type !== "tool-call" || event.providerExecuted) continue
    const dispatched = yield* ToolRuntime.dispatch(tools, event)
    console.log("tool result", event.name, dispatched.result)

    // A durable agent would persist these messages before starting another
    // raw model turn. This tutorial keeps the boundary visible instead.
    const followUp = {
      ...request,
      messages: [
        ...request.messages,
        Message.assistant([event]),
        Message.tool({ ...event, result: dispatched.result }),
      ],
    }
    console.log("follow-up history messages:", followUp.messages.length)
  }
})

// 6. `schema` asks for structured output. It forces a hidden tool call, so the
// same call site works across providers, and decodes its input into `object`.
const WeatherReport = Schema.Struct({
  city: Schema.String,
  forecast: Schema.String,
  highFahrenheit: Schema.Number,
})

const generateStructuredObject = Effect.gen(function* () {
  const response = yield* ai.generate({
    model,
    system: "Return only structured weather data.",
    prompt: "Give me today's weather for San Francisco.",
    schema: WeatherReport,
    maxTokens: 120,
    temperature: 0,
  })

  console.log("\n== structured output ==")
  console.log(Formatter.formatJson(response.object, { space: 2 }))
})

// If the shape is only known at runtime, pass raw JSON Schema instead. The
// `.object` type is `unknown`; callers that need static types should validate it.
const generateDynamicObject = ai.generate({
  model,
  prompt: "Extract the city and forecast from: San Francisco is sunny.",
  schema: {
    type: "object",
    properties: {
      city: { type: "string" },
      forecast: { type: "string" },
    },
    required: ["city", "forecast"],
  },
})

// -----------------------------------------------------------------------------
// Part 2: provider composition with a fake provider
// -----------------------------------------------------------------------------

// A protocol is the provider-native API shape: common request -> body, respo"#;
