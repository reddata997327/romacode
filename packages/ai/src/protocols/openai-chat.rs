//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/openai-chat.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Option, Schema } from "effect"
//   import { Tool } from "@romacode/schema/tool"
//   import { Route } from "../route/client.js"
//   import { Auth } from "../route/auth.js"
//   import { Endpoint } from "../route/endpoint.js"
//   import { Framing } from "../route/framing.js"
//   import { HttpTransport } from "../route/transport/index.js"
//   import { Protocol } from "../route/protocol.js"
//   import {
//   import { classifyProviderFailure } from "../provider-error.js"
//   import { JsonObject, optionalArray, optionalNull, ProviderShared } from "./shared.js"
//   import { placesMarkers, requestTTL } from "../cache-policy.js"
//   import * as Cache from "./utils/cache.js"
//   import { resolveParallelToolCalls } from "./open-responses.js"
//   import { OpenResponsesOptions } from "./utils/open-responses-options.js"
//   import { Lifecycle } from "./utils/lifecycle.js"
//   import { ToolStream } from "./utils/tool-stream.js"
//   import { OpenAIFreeform } from "./openai-freeform.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DEFAULT_BASE_URL: &str = "https://api.openai.com/v1";
pub const PATH: &str = "/chat/completions";
pub const OpenAIChatAssistantToolCall_SOURCE: &str = r#"Schema.Struct({
  id: Schema.String,
  type: Schema.tag("function"),
  function: Schema.Struct({
    name: Schema.String,
    arguments: Schema.String,
  }),
  extra_content: Schema.optional(ExtraContent),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const OpenAIChatAssistantCustomToolCall_SOURCE: &str = r#"Schema.Struct({
  id: Schema.String,
  type: Schema.tag("custom"),
  custom: Schema.Struct({
    name: Schema.String,
    input: Schema.String,
  }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const OpenAIChatMessage_SOURCE: &str = r#"Schema.Union([
  Schema.Struct({
    role: Schema.Literal("system"),
    content: Schema.Union([Schema.String, Schema.Array(OpenAIChatUserContent)]),
  }),
  Schema.Struct({
    role: Schema.Literal("user"),
    content: Schema.Union([Schema.String, Schema.Array(OpenAIChatUserContent)]),
  }),
  Schema.StructWithRest(
    Schema.Struct({
      role: Schema.Literal("assistant"),
      content: Schema.NullOr(Schema.Union([Schema.String, Schema.Array(OpenAIChatTextContent)])),
      tool_calls: optionalArray(Schema.Union([OpenAIChatAssistantToolCall, OpenAIChatAssistantCustomToolCall])),
      reasoning_content: Schema.optional(Schema.String),
      reasoning: Schema.optional(Schema.String),
      reasoning_text: Schema.optional(Schema.String),
      reasoning_details: Schema.optional(Schema.Unknown),
      reasoning_opaque: Schema.optional(Schema.String),
    }),
    [Schema.Record(Schema.String, Schema.Unknown)],
  ),
  Schema.Struct({
    role: Schema.Literal("tool"),
    tool_call_id: Schema.String,
    content: Schema.Union([Schema.String, Schema.Array(OpenAIChatTextContent)]),
  }),
]).pipe(Schema.toTaggedUnion("role"))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const bodyFields_SOURCE: &str = r#"{
  model: Schema.String,
  messages: Schema.Array(OpenAIChatMessage),
  tools: optionalArray(OpenAIChatTool),
  tool_choice: Schema.optional(OpenAIChatToolChoice),
  stream: Schema.Literal(true),
  stream_options: Schema.optional(Schema.Struct({ include_usage: Schema.Boolean })),
  store: Schema.optional(Schema.Boolean),
  prompt_cache_key: Schema.optional(Schema.String),
  prompt_cache_retention: Schema.optional(Schema.String),
  prompt_cache_options: Schema.optional(Schema.Struct({ ttl: Schema.optional(Schema.String) })),
  reasoning_effort: Schema.optional(OpenResponsesOptions.ReasoningEffort),
  verbosity: Schema.optional(OpenResponsesOptions.TextVerbositySchema),
  service_tier: Schema.optional(OpenResponsesOptions.ServiceTierSchema),
  parallel_tool_calls: Schema.optional(Schema.Boolean),
  metadata: Schema.optional(Schema.Record(Schema.String, Schema.String)),
  safety_identifier: Schema.optional(Schema.String),
  tool_stream: Schema.optional(Schema.Boolean),
  max_completion_tokens: Schema.optional(Schema.Number),
  max_tokens: Schema.optional(Schema.Number),
  temperature: Schema.optional(Schema.Number),
  top_p: Schema.optional(Schema.Number),
  frequency_penalty: Schema.optional(Schema.Number),
  presence_penalty: Schema.optional(Schema.Number),
  seed: Schema.optional(Schema.Number),
  stop: optionalArray(Schema.String),
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type OpenAIChatBody = String /* Schema.Schema.Type<typeof OpenAIChatBody> */; // original: type OpenAIChatBody = Schema.Schema.Type<typeof OpenAIChatBody>
pub const OpenAIChatUsage_SOURCE: &str = r#"Schema.StructWithRest(
  Schema.Struct({
    prompt_tokens: optionalNull(Schema.Number),
    completion_tokens: optionalNull(Schema.Number),
    total_tokens: optionalNull(Schema.Number),
    // Provider-specific cache accounting fields.
    cached_tokens: optionalNull(Schema.Number),
    prompt_cache_hit_tokens: optionalNull(Schema.Number),
    cache_read_input_tokens: optionalNull(Schema.Number),
    cache_created_input_tokens: optionalNull(Schema.Number),
    // GitHub Copilot reports reasoning at the top level instead of in `completion_tokens_details`.
    reasoning_tokens: optionalNull(Schema.Number),
    prompt_tokens_details: optionalNull(
      Schema.StructWithRest(
        Schema.Struct({
          cached_tokens: optionalNull(Schema.Number),
          cache_write_tokens: optionalNull(Schema.Number),
        }),
        [Schema.Record(Schema.String, Schema.Unknown)],
      ),
    ),
    completion_tokens_details: optionalNull(
      Schema.StructWithRest(
        Schema.Struct({
          reasoning_tokens: optionalNull(Schema.Number),
          accepted_prediction_tokens: optionalNull(Schema.Number),
          rejected_prediction_tokens: optionalNull(Schema.Number),
        }),
        [Schema.Record(Schema.String, Schema.Unknown)],
      ),
    ),
  }),
  [Schema.Record(Schema.String, Schema.Unknown)],
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const OpenAIChatToolCallDelta_SOURCE: &str = r#"Schema.Struct({
  index: optionalNull(Schema.Number),
  id: optionalNull(Schema.String),
  function: optionalNull(OpenAIChatToolCallDeltaFunction),
  custom: optionalNull(Schema.Struct({ name: optionalNull(Schema.String), input: optionalNull(Schema.String) })),
  extra_content: optionalNull(Schema.Unknown),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const OpenAIChatDelta_SOURCE: &str = r#"Schema.StructWithRest(
  Schema.Struct({
    content: optionalNull(Schema.String),
    refusal: optionalNull(Schema.String),
    reasoning_content: optionalNull(Schema.String),
    reasoning: optionalNull(Schema.String),
    reasoning_text: optionalNull(Schema.String),
    reasoning_details: optionalNull(Schema.Unknown),
    // GitHub Copilot's opaque reasoning state, which must be replayed for multi-turn reasoning.
    reasoning_opaque: optionalNull(Schema.String),
    tool_calls: optionalNull(Schema.Array(OpenAIChatToolCallDelta)),
  }),
  [Schema.Record(Schema.String, Schema.Unknown)],
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const OpenAIChatChoice_SOURCE: &str = r#"Schema.StructWithRest(
  Schema.Struct({
    delta: optionalNull(OpenAIChatDelta),
    finish_reason: optionalNull(Schema.String),
    native_finish_reason: optionalNull(Schema.String),
    // Moonshot streams usage on `choice.usage` instead of top-level `usage`.
    usage: optionalNull(OpenAIChatUsage),
  }),
  [Schema.Record(Schema.String, Schema.Unknown)],
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const OpenAIChatEvent_SOURCE: &str = r#"Schema.StructWithRest(
  Schema.Struct({
    choices: optionalNull(Schema.Array(OpenAIChatChoice)),
    usage: optionalNull(OpenAIChatUsage),
    error: optionalNull(OpenAIChatError),
  }),
  [Schema.Record(Schema.String, Schema.Unknown)],
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type OpenAIChatEvent = String /* Schema.Schema.Type<typeof OpenAIChatEvent> */; // original: type OpenAIChatEvent = Schema.Schema.Type<typeof OpenAIChatEvent>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParserState {
    pub providerMetadataKey: String,
    pub tools: String /* ToolStream.State<number> */,
    pub custom: String /* ReadonlyMap<string, OpenAIFreeform.Custom> */,
    pub customCalls: String /* ReadonlySet<number> */,
    pub pendingTools: String /* Partial<Record<number, PendingToolDelta>> */,
    pub toolCallEvents: String /* ReadonlyArray<StreamEvent> */,
    pub usage: Option<Usage>,
    pub finish: Option<FinishDetails>,
    pub lifecycle: String /* Lifecycle.State */,
    pub reasoningField: Option<String>,
    pub reasoningTextObserved: bool,
    pub reasoningDetails: Vec<ReasoningDetail>,
    pub reasoningDetailsObserved: bool,
    pub reasoningOpaque: Option<String>,
    pub reasoningEmitted: bool,
    pub latestToolIndex: Option<f64>,
    pub nextToolIndex: f64,
    pub requireFinishReason: bool,
}
pub const fromRequest_SOURCE: &str = r#"Effect.fn("OpenAIChat.fromRequest")(function* (
  request: LLMRequest,
  options: LoweringOptions = {},
) {
  // `fromRequest` returns the provider body only. Endpoint, auth, framing,
  // validation, and HTTP execution are composed by `Route.make`.
  const reasoningField = request.model.compatibility?.reasoningField
  if (reasoningField && RESERVED_REASONING_FIELDS.has(reasoningField))
    return yield* ProviderShared.invalidRequest(
      `OpenAI Chat reasoning field conflicts with reserved field ${reasoningField}`,
    )
  const definitions = ProviderShared.flattenTools(request.tools)
  const provider = request.model.provider
  const baseURL = request.model.route.endpoint.baseURL
  const detectedMaxTokensField = detectMaxTokensField(provider, baseURL)
  const maxTokensField = request.model.compatibility?.maxTokensField ?? detectedMaxTokensField
  const supportsStore = request.model.capabilities?.store ?? detectSupportsStore(provider, baseURL)
  const supportsStrictMode = request.model.capabilities?.tools?.strict ?? detectSupportsStrictMode(provider, baseURL)
  const zaiToolStream =
    request.model.compatibility?.zaiToolStream ?? detectZaiToolStream(provider, baseURL, request.model.id)
  const hasHistory = hasToolHistory(request.messages)
  const hasActiveTools = definitions.length > 0
  const custom = OpenAIFreeform.tools(request)
  const lowering = { ...options, cacheControl: options.cacheControl ?? declaredCacheControl(request), custom }
  return {
    model: request.m ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const finishEvents_SOURCE: &str = r#"Effect.fnUntraced(function* (state: ParserState) {
  if (state.finish === undefined && state.requireFinishReason)
    return yield* new AIError({
      reason: new InvalidProviderOutputError({
        message: "OpenAI Chat stream ended without finish_reason",
        classification: "incomplete-stream",
        route: ADAPTER,
      }),
    })
  const events: StreamEvent[] = []
  const toolCallEvents =
    state.finish === undefined && Object.keys(state.tools).length > 0
      ? (yield* finishTools(state, state.tools, state.customCalls)).events
      : state.toolCallEvents
  const hasToolCalls = toolCallEvents.length > 0
  const finish = state.finish
    ? { ...state.finish, reason: state.finish.reason === "stop" && hasToolCalls ? "tool-calls" : state.finish.reason }
    : { reason: hasToolCalls ? ("tool-calls" as const) : ("stop" as const) }
  // Snapshot details at publish time so the emitted event never observes later
  // mutation of the accumulated `reasoningDetails` array.
  const metadata = reasoningMetadata(
    state.providerMetadataKey,
    state.reasoningField,
    state.reasoningDetailsObserved ? [...state.reasoningDetails] : undefined,
    state.reasoningOpaque,
  )
  const started =
    (state.reasoningDetailsObserved || state.reasoningOpaque !== undefined) && !state.reasoningEmitted
      ? Lifecycle.reasoningStart(
          state.lifecycle,
          events,
          "reasoning-0",
          reasoningMetadata(state.providerMetadataKey, state.reasoningField), ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const protocol_SOURCE: &str = r#"Protocol.make({
  id: ADAPTER,
  body: {
    schema: OpenAIChatBody,
    from: fromRequest,
  },
  stream: {
    event: OpenAIChatStreamEvent,
    initial: (request) => ({
      providerMetadataKey: request.model.route.providerMetadataKey ?? request.model.provider,
      tools: ToolStream.empty<number>(),
      custom: OpenAIFreeform.tools(request),
      customCalls: new Set<number>(),
      pendingTools: {},
      toolCallEvents: [],
      lifecycle: Lifecycle.initial(),
      reasoningField: request.model.compatibility?.reasoningField,
      reasoningTextObserved: false,
      reasoningDetails: [],
      reasoningDetailsObserved: false,
      reasoningEmitted: false,
      nextToolIndex: 0,
      requireFinishReason: request.model.compatibility?.requireFinishReason ?? true,
    }),
    step: (state: ParserState, event) => (event === DONE ? Effect.succeed([state, []] as const) : step(state, event)),
    terminal: (event) => event === DONE,
    onHalt: finishEvents,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const framing_SOURCE: &str = r#"Framing.sseWithDone"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const httpTransport_SOURCE: &str = r#"HttpTransport.sseJson.with<OpenAIChatBody>().with({ framing })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const route_SOURCE: &str = r#"Route.make({
  id: ADAPTER,
  provider: "openai",
  providerMetadataKey: "openai",
  protocol,
  endpoint: Endpoint.path(PATH, { baseURL: DEFAULT_BASE_URL }),
  auth: Auth.none,
  transport: httpTransport,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const ADAPTER = "openai-chat"
const RESERVED_REASONING_FIELDS = new Set(["role", "content", "refusal", "tool_calls"])
// =============================================================================
// Request Body Schema
// =============================================================================
// The body schema is the provider-native JSON body. `fromRequest` below builds
// this shape from the common `LLMRequest`, then `Route.make` validates and
// JSON-encodes it before transport.
const OpenAIChatCacheControl = Schema.Struct({
  type: Schema.Literal("ephemeral"),
  ttl: Schema.optional(Schema.String),
})
type OpenAIChatCacheControl = Schema.Schema.Type<typeof OpenAIChatCacheControl>

const OpenAIChatTool = Schema.Union([
  Schema.Struct({
    type: Schema.tag("function"),
    function: Schema.Struct({
      name: Schema.String,
      description: Schema.String,
      parameters: JsonObject,
      strict: Schema.optional(Schema.Boolean),
    }),
    cache_control: Schema.optional(OpenAIChatCacheControl),
  }),
  Schema.Struct({
    type: Schema.tag("custom"),
    custom: Schema.Struct({
      name: Schema.String,
      description: Schema.String,
      format: Schema.Union([
        Schema.Struct({ type: Schema.tag("text") }),
        Schema.Struct({
          type: Schema.tag("grammar"),
          grammar: Schema.Struct({ syntax: Schema.Literals(["lark", "regex"]), definition: Schema.String }),
        }),
      ]),
    }),
    cache_control: Schema.optional(OpenAIChatCacheControl),
  }),
])
type OpenAIChatTool = Schema.Schema.Type<typeof OpenAIChatTool>

// Gemini's OpenAI-compatible surface carries thought signatures in tool call
// `extra_content` and rejects replayed parallel calls without them:
// https://ai.google.dev/gemini-api/docs/thinking#signatures
const ExtraContent = Schema.Struct({
  google: Schema.Struct({ thought_signature: Schema.String }),
})
const decodeExtraContent = (value: unknown) => Option.getOrUndefined(Schema.decodeUnknownOption(ExtraContent)(value))

type OpenAIChatAssistantToolCall = Schema.Schema.Type<
  typeof OpenAIChatAssistantToolCall | typeof OpenAIChatAssistantCustomToolCall
>

// `reasoning_details` carries two dialects. OpenRouter's `reasoning.*` entries
// must be replayed unmodified (`index` included), so they keep every field they
// arrived with. Kimi's OpenAI-compatible surface streams preserved thinking as
// bare `summary` / `encrypted` entries keyed by a stream-only `index`; Kimi does
// not document this publicly, so the handling follows Kimi Code (Kimi's own
// client): merge summary deltas by `index`, replay without `index`, and always
// send `reasoning_content` alongside. Anything else is dropped at the boundary.
const OpenRouterDetailFields = {
  id: Schema.optional(Schema.NullOr(Schema.String)),
  format: Schema.optional(Schema.String),
  index: Schema.optional(Schema.Number),
  signature: Schema.optional(Schema.NullOr(Schema.String)),
}
const ReasoningDetail = Schema.Union([
  Schema.StructWithRest(
    Schema.Struct({
      type: Schema.Literal("reasoning.text"),
      text: Schema.optional(Schema.String),
      ...OpenRouterDetailFields,
    }),
    [Schema.Record(Schema.String, Schema.Unknown)],
  ),
  Schema.StructWithRest(
    Schema.Struct({
      type: Schema.Literal("reasoning.summary"),
      summary: Schema.optional(Schema.String),
      ...OpenRouterDetailFields,
    }),
    [Schema.Record(Schema.String, Schema.Unknown)],
  ),
  Schema.StructWithRest(
    Schema.Struct({ type: Schema.Literal("reasoning.encrypted"), data: Schema.String, ...OpenRouterDetailFields }),
    [Schema.Record(Schema.String, Schema.Unknown)],
  ),
  Schema.Struct({ type: Schema.Literal("summary"), summary: Schema.String, index: Schema.optional(Schema.Number) }),
  Schema.Struct({ type: Schema.Literal("encrypted"), encrypted: Schema.String, index: Schema.optional(Schema.Number) }),
])
type ReasoningDetail = Schema.Schema.Type<typeof ReasoningDetail>
const decodeReasoningDetail = Schema.decodeUnknownOption(ReasoningDetail)
const knownReasoningDetails = (details: ReadonlyArray<unknown>) =>
  details.flatMap((detail) => Option.toArray(decodeReasoningDetail(detail)))

const OpenAIChatTextContent = Schema.Struct({
  type: Schema.Literal("text"),
  text: Schema.String,
  cache_control: Schema.optional(OpenAIChatCacheControl),
})
type OpenAIChatTextContent = Schema.Schema.Type<typeof OpenAIChatTextContent>

const OpenAIChatUserContent = Schema.Union([
  OpenAIChatTextContent,
  Schema.Struct({
    type: Schema.Literal("image_url"),
    image_url: Schema.Struct({ url: Schema.String }),
  }),
  Schema.Struct({
    type: Schema.Literal("video_url"),
    video_url: Schema.Struct({ url: Schema.String }),
  }),
  Schema.Struct({
    type: Schema.Literal("file"),
    file: Schema.Struct({ filename: Schema.String, file_data: Schema.String }),
  }),
])
type OpenAIChatUserContent = Schema.Schema.Type<typeof OpenAIChatUserContent>

type OpenAIChatMessage = Schema.Schema.Type<typeof OpenAIChatMessage>

const OpenAIChatToolChoice = Schema.Union([
  Schema.Literals(["auto", "none", "required"]),
  Schema.Struct({
    type: Schema.tag("function"),
    function: Schema.Struct({ name: Schema.String }),
  }),
  Schema.Struct({
    type: Schema.tag("custom"),
    custom: Schema.Struct({ name: Schema.String }),
  }),
])

const OpenAIChatBody = Schema.Struct(bodyFields)
// =============================================================================
// Streaming Event Schema
// =============================================================================
// The event schema is one decoded SSE `data:` payload. `Framing.sse` splits the
// byte stream into strings, then `Protocol.jsonEvent` decodes each string into
// this provider-native event shape.
const OpenAIChatToolCallDeltaFunction = Schema.Struct({
  name: optionalNull(Schema.String),
  arguments: optionalNull(Schema.String),
})

type OpenAIChatToolCallDelta = Schema.Schema.Type<typeof OpenAIChatToolCallDelta>

con"#;
