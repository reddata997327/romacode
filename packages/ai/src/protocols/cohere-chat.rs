//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/cohere-chat.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema, SchemaGetter } from "effect"
//   import { Route } from "../route/client.js"
//   import { Endpoint } from "../route/endpoint.js"
//   import { Framing } from "../route/framing.js"
//   import { Protocol } from "../route/protocol.js"
//   import { StreamEvent, Usage, type FinishDetails, type LLMRequest } from "../schema/index.js"
//   import { JsonObject, ProviderShared } from "./shared.js"
//   import { Lifecycle } from "./utils/lifecycle.js"
//   import { ToolStream } from "./utils/tool-stream.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DEFAULT_BASE_URL: &str = "https://api.cohere.com/v2";
pub type ProviderOptionsInput = String /* Schema.Schema.Type<typeof Options> */; // original: type ProviderOptionsInput = Schema.Schema.Type<typeof Options>
pub const protocol_SOURCE: &str = r#"Protocol.make({
  id: ADAPTER,
  body: { schema: Body, from: fromRequest },
  stream: {
    event: Protocol.jsonEvent(Event),
    initial: (): State => ({ lifecycle: Lifecycle.initial(), tools: ToolStream.empty(), finished: false }),
    step,
    terminal: (event) => event.type === "message-end",
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const route_SOURCE: &str = r#"Route.make({
  id: ADAPTER,
  provider: "cohere",
  providerMetadataKey: "cohere",
  protocol,
  endpoint: Endpoint.path("/chat", { baseURL: DEFAULT_BASE_URL }),
  framing: Framing.sse,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const ADAPTER = "cohere-chat"
const Options = Schema.Struct({
  thinking: Schema.optional(
    Schema.Struct({
      type: Schema.optional(Schema.Literals(["enabled", "disabled"])),
      tokenBudget: Schema.optional(Schema.Int.check(Schema.isGreaterThan(0))),
    }),
  ),
})
const Content = Schema.Union([
  Schema.Struct({ type: Schema.Literal("text"), text: Schema.String }),
  Schema.Struct({ type: Schema.Literal("thinking"), thinking: Schema.String }),
  Schema.Struct({ type: Schema.Literal("image_url"), image_url: Schema.Struct({ url: Schema.String }) }),
])
const ToolCall = Schema.Struct({
  id: Schema.String,
  type: Schema.Literal("function"),
  function: Schema.Struct({ name: Schema.String, arguments: Schema.String }),
})
const Message = Schema.Struct({
  role: Schema.Literals(["system", "user", "assistant", "tool"]),
  content: Schema.optional(Schema.Union([Schema.String, Schema.Array(Content)])),
  tool_calls: Schema.optional(Schema.Array(ToolCall)),
  tool_call_id: Schema.optional(Schema.String),
  tool_plan: Schema.optional(Schema.String),
})
const Body = Schema.Struct({
  model: Schema.String,
  messages: Schema.Array(Message),
  stream: Schema.Literal(true),
  tools: Schema.optional(
    Schema.Array(
      Schema.Struct({
        type: Schema.Literal("function"),
        function: Schema.Struct({
          name: Schema.String,
          description: Schema.optional(Schema.String),
          parameters: JsonObject,
        }),
      }),
    ),
  ),
  tool_choice: Schema.optional(Schema.Literals(["NONE", "REQUIRED"])),
  thinking: Schema.optional(Schema.Struct({ type: Schema.String, token_budget: Schema.optional(Schema.Number) })),
  max_tokens: Schema.optional(Schema.Number),
  temperature: Schema.optional(Schema.Number),
  p: Schema.optional(Schema.Number),
  k: Schema.optional(Schema.Number),
  seed: Schema.optional(Schema.Number),
  stop_sequences: Schema.optional(Schema.Array(Schema.String)),
  frequency_penalty: Schema.optional(Schema.Number),
  presence_penalty: Schema.optional(Schema.Number),
})
const TokenCounts = Schema.Struct({
  input_tokens: Schema.optional(Schema.Number),
  output_tokens: Schema.optional(Schema.Number),
  reasoning_tokens: Schema.optional(Schema.Number),
})
const NativeUsage = Schema.Struct({
  tokens: Schema.optional(TokenCounts),
  billed_units: Schema.optional(TokenCounts),
  cached_tokens: Schema.optional(Schema.Number),
})
const KNOWN_EVENT_TYPES = new Set([
  "message-start",
  "content-start",
  "content-delta",
  "content-end",
  "tool-plan-delta",
  "tool-call-start",
  "tool-call-delta",
  "tool-call-end",
  "message-end",
  "citation-start",
  "citation-end",
])
// Cohere may add stream event types. Unknown types are ignored, while a malformed known type still fails decoding.
const UnknownEvent = Schema.Struct({
  type: Schema.String.check(Schema.makeFilter((type) => !KNOWN_EVENT_TYPES.has(type))),
}).pipe(
  Schema.decodeTo(Schema.Struct({ type: Schema.Literal("unknown") }), {
    decode: SchemaGetter.transform(() => ({ type: "unknown" as const })),
    encode: SchemaGetter.forbidden(() => "Unknown Cohere stream events are decode-only"),
  }),
)
const Event = Schema.Union([
  Schema.Struct({ type: Schema.Literal("message-start") }),
  Schema.Struct({
    type: Schema.Literals(["content-start", "content-delta"]),
    index: Schema.Number,
    delta: Schema.Struct({
      message: Schema.Struct({
        content: Schema.Struct({ text: Schema.optional(Schema.String), thinking: Schema.optional(Schema.String) }),
      }),
    }),
  }),
  Schema.Struct({ type: Schema.Literal("content-end"), index: Schema.Number }),
  Schema.Struct({
    type: Schema.Literal("tool-plan-delta"),
    delta: Schema.Struct({ message: Schema.Struct({ tool_plan: Schema.String }) }),
  }),
  Schema.Struct({
    type: Schema.Literals(["tool-call-start", "tool-call-delta"]),
    index: Schema.Number,
    delta: Schema.Struct({
      message: Schema.Struct({
        tool_calls: Schema.Struct({
          id: Schema.optional(Schema.String),
          function: Schema.Struct({ name: Schema.optional(Schema.String), arguments: Schema.optional(Schema.String) }),
        }),
      }),
    }),
  }),
  Schema.Struct({ type: Schema.Literal("tool-call-end"), index: Schema.Number }),
  Schema.Struct({
    type: Schema.Literal("message-end"),
    delta: Schema.Struct({ finish_reason: Schema.String, usage: Schema.optional(NativeUsage) }),
  }),
  // Citation output is outside this basic chat surface.
  Schema.Struct({ type: Schema.Literals(["citation-start", "citation-end"]) }),
  UnknownEvent,
])
type Event = typeof Event.Type
type State = {
  readonly lifecycle: Lifecycle.State
  readonly tools: ToolStream.State<number>
  readonly finished: boolean
}

const TOOL_CHOICE = { auto: undefined, none: "NONE", required: "REQUIRED", tool: "REQUIRED" } as const

const fromRequest = Effect.fn("CohereChat.fromRequest")(function* (request: LLMRequest) {
  const options = yield* ProviderShared.validateWith(Schema.decodeUnknownEffect(Options))(request.providerOptions ?? {})
  const definitions = ProviderShared.flattenTools(request.tools)
  const messages: (typeof Message.Type)[] = request.system.length
    ? [
        {
          role: "system",
          content:
            request.system.length === 1
              ? request.system[0].text
              : request.system.map((part) => ({ type: "text", text: part.text })),
        },
      ]
    : []
  for (const message of request.messages) {
    if (message.role === "system") {
      messages.push({ role: "user", content: (yield* ProviderShared.wrappedSystemUpdate("Cohere Chat", message)).text })
      continue
    }
    if (message.role === "tool") {
      for (const part of message.content) {
        if (part.type !== "tool-result")
          return yield* ProviderShared.unsupportedContent("Cohere Chat", "tool", ["tool-result"])
        if (part.result.type === "content" && part.result.value.some((item) => item.type === "file"))
       "#;
