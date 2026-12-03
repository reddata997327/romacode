//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/google-interactions.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Option, Schema, SchemaGetter, Stream } from "effect"
//   import { Route } from "../route/client.js"
//   import { Auth } from "../route/auth.js"
//   import { Endpoint } from "../route/endpoint.js"
//   import { Protocol } from "../route/protocol.js"
//   import {
//   import {
//   import { Media } from "../media.js"
//   import { classifyProviderFailure, providerErrorMessage } from "../provider-error.js"
//   import { encodeJson } from "../utils/json.js"
//   import { JsonObject, knownString, lenient, optionalNull, ProviderShared } from "./shared.js"
//   import { Lifecycle } from "./utils/lifecycle.js"
//   import { MediaInput } from "./utils/media-input.js"
//   import { GeminiGenerateContent } from "./utils/gemini-generate-content.js"
//   import { ToolStream } from "./utils/tool-stream.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DEFAULT_BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta";
pub type OptionsInput = String /* typeof Options.Encoded */; // original: type OptionsInput = typeof Options.Encoded
pub type ProviderOptionsInput = OptionsInput; // original: type ProviderOptionsInput = OptionsInput
pub const mediaContent_SOURCE: &str = r#"Effect.fnUntraced(function* (asset: Media.Asset) {
  if (
    asset.kind !== "image" &&
    asset.kind !== "audio" &&
    asset.kind !== "video" &&
    asset.mediaType !== "application/pdf" &&
    asset.mediaType !== "text/csv" &&
    !OFFICE_DOCUMENT_MIME_TYPES.has(asset.mediaType)
  )
    return yield* ProviderShared.invalidRequest(
      `Google Interactions does not support ${asset.mediaType} document input`,
    )
  const type: (typeof MediaContent.Type)["type"] =
    asset.kind === "image" || asset.kind === "audio" || asset.kind === "video" ? asset.kind : "document"
  const uri =
    asset.kind === "video" && asset.source.type === "url" && /^https?:\/\//i.test(asset.source.url)
      ? asset.source.url
      : MediaInput.refID(asset, ProviderID.make("google"))
  if (uri !== undefined) return { type, uri, mime_type: asset.mediaType }
  const inline = yield* ProviderShared.requireInlineMedia("Google Interactions", asset)
  return { type, data: inline.base64, mime_type: inline.mime }
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Prepared {
    pub http: String /* HttpTransport.HttpPrepared<string> */,
    pub input: String /* TransportPrepareInput<Body> */,
}
pub const transport_SOURCE: &str = r#"{
  id: sse.id,
  prepare: (input) => sse.prepare(input).pipe(Effect.map((http) => ({ http, input }))),
  execute: (prepared, request, runtime) =>
    Effect.gen(function* () {
      const label = `${request.model.provider}/${request.model.route.id}`
      const raw = new WeakMap<object, string>()
      const respond = (
        execution: TransportExecution<string>,
        resume?: Resume,
      ): Stream.Stream<Event | NextRequest, AIError> =>
        Stream.suspend(() => {
          let token = resume?.token
          let owner: string | undefined
          let status: string | undefined
          let contentSinceToken = false
          let terminal = false
          let dropped: AIError | undefined
          const pendingTools = new Set<number>()
          return execution.frames.pipe(
            Stream.mapEffect((frame) =>
              decodeEvent(frame).pipe(
                Effect.mapError((cause) =>
                  ProviderShared.eventError(ADAPTER, `Invalid ${label} stream event`, frame, cause),
                ),
                Effect.map((event) => {
                  raw.set(event, frame)
                  switch (event.event_type) {
                    case "interaction.created":
                      owner = event.interaction.id
                      break
                    case "interaction.status_update":
                      status = event.status
                      owner = event.interaction_id ?? owner
                      if (event.continuation_ ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const protocol_SOURCE: &str = r#"Protocol.make({
  id: ADAPTER,
  sanitizer: "gemini",
  body: { schema: Body, from: fromRequest },
  stream: {
    event: Schema.Union([Schema.instanceOf(NextRequest), Schema.toType(Event), WireEvent]),
    initial: (request): ParserState => ({
      route: `${request.model.provider}/${request.model.route.id}`,
      metadataKey: request.model.route.providerMetadataKey ?? request.model.provider,
      lifecycle: Lifecycle.initial(),
      hop: 0,
      hasToolCalls: false,
      continuedUsage: [],
      steps: {},
      tools: ToolStream.empty<number>(),
    }),
    step,
    terminal: (event) =>
      !(event instanceof NextRequest) &&
      event.event_type === "interaction.completed" &&
      event.interaction.status !== CONTINUATION,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const route_SOURCE: &str = r#"Route.make({
  id: ADAPTER,
  provider: "google",
  providerMetadataKey: "google",
  protocol,
  endpoint: Endpoint.path("/interactions", { baseURL: DEFAULT_BASE_URL }),
  auth: Auth.none,
  transport,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const ADAPTER = "google-interactions"
const CONTINUATION = "requires_continuation"
// Matches Google's GenAI SDKs (Python, JS, and Go).
const MAX_STREAM_RECONNECTS_WITHOUT_PROGRESS = 3
const SKIP_THOUGHT_SIGNATURE_VALIDATOR = "skip_thought_signature_validator"
// =============================================================================
// Public Model Input
// =============================================================================
const ThinkingLevel = knownString<"minimal" | "low" | "medium" | "high">()
const Options = Schema.Struct({
  previousInteractionId: lenient(Schema.String),
  store: lenient(Schema.Boolean),
  thinkingLevel: lenient(ThinkingLevel),
  thinkingSummaries: lenient(knownString<"auto" | "none">()),
  serviceTier: lenient(knownString<"standard" | "flex" | "priority" | "deferred">()),
  safetySettings: lenient(Schema.Array(GeminiGenerateContent.SafetySetting)),
})
const decodeOptions = ProviderShared.validateWith(Schema.decodeUnknownEffect(Options))

// =============================================================================
// Request Body Schema
// =============================================================================
const Text = Schema.Struct({ type: Schema.Literal("text"), text: Schema.String })
const MediaContent = Schema.Struct({
  type: Schema.Literals(["image", "audio", "video", "document"]),
  data: Schema.optional(Schema.String),
  uri: Schema.optional(Schema.String),
  mime_type: Schema.String,
})
const Content = Schema.Union([Text, MediaContent])
const InputStep = Schema.Union([
  Schema.Struct({ type: Schema.Literals(["user_input", "model_output"]), content: Schema.Array(Content) }),
  Schema.Struct({
    type: Schema.Literal("thought"),
    signature: Schema.optional(Schema.String),
    summary: Schema.optional(Schema.Array(Text)),
  }),
  Schema.Struct({
    type: Schema.Literal("function_call"),
    id: Schema.String,
    name: Schema.String,
    arguments: Schema.Unknown,
    signature: Schema.optional(Schema.String),
  }),
  Schema.Struct({
    type: Schema.Literal("function_result"),
    call_id: Schema.String,
    name: Schema.String,
    result: Schema.Unknown,
    is_error: Schema.optional(Schema.Boolean),
  }),
])
type InputStep = typeof InputStep.Type
const ToolChoice = Schema.Union([
  Schema.Literals(["auto", "any", "none"]),
  Schema.Struct({ allowed_tools: Schema.Struct({ mode: Schema.Literal("any"), tools: Schema.Array(Schema.String) }) }),
])
const Body = Schema.Struct({
  model: Schema.String,
  input: Schema.optional(Schema.Array(InputStep)),
  stream: Schema.Literal(true),
  store: Schema.Boolean,
  previous_interaction_id: Schema.optional(Schema.String),
  continuation_token: Schema.optional(Schema.String),
  system_instruction: Schema.optional(Schema.String),
  service_tier: Schema.optional(Schema.String),
  safety_settings: Schema.optional(Schema.Array(Schema.Struct({ type: Schema.String, threshold: Schema.String }))),
  tools: Schema.optional(
    Schema.Array(
      Schema.Struct({
        type: Schema.Literal("function"),
        name: Schema.String,
        description: Schema.String,
        parameters: JsonObject,
      }),
    ),
  ),
  generation_config: Schema.Struct({
    max_output_tokens: Schema.optional(Schema.Number),
    temperature: Schema.optional(Schema.Number),
    top_p: Schema.optional(Schema.Number),
    seed: Schema.optional(Schema.Number),
    stop_sequences: Schema.optional(Schema.Array(Schema.String)),
    thinking_level: Schema.optional(ThinkingLevel),
    thinking_summaries: Schema.optional(Schema.String),
    tool_choice: Schema.optional(ToolChoice),
  }),
})

// =============================================================================
// Streaming Event Schema
// =============================================================================
const RawUsage = Schema.StructWithRest(
  Schema.Struct({
    total_input_tokens: optionalNull(Schema.Number),
    total_cached_tokens: optionalNull(Schema.Number),
    total_output_tokens: optionalNull(Schema.Number),
    total_thought_tokens: optionalNull(Schema.Number),
    total_tokens: optionalNull(Schema.Number),
    raw_prompt_token: optionalNull(Schema.Number),
  }),
  [Schema.Record(Schema.String, Schema.Unknown)],
)
type RawUsage = typeof RawUsage.Type
const OutputStep = Schema.Struct({
  type: Schema.String,
  id: Schema.optional(Schema.String),
  name: Schema.optional(Schema.String),
  arguments: Schema.optional(JsonObject),
  signature: Schema.optional(Schema.String),
  summary: Schema.optional(Schema.Array(Text)),
  content: Schema.optional(Schema.Array(Schema.Struct({ type: Schema.String, text: Schema.optional(Schema.String) }))),
})
type OutputStep = typeof OutputStep.Type
const KNOWN_DELTA_TYPES = new Set([
  "text",
  "text_annotation_delta",
  "arguments_delta",
  "thought_signature",
  "thought_summary",
])
const UnknownDelta = Schema.Struct({
  type: Schema.String.check(Schema.makeFilter((type) => !KNOWN_DELTA_TYPES.has(type))),
}).pipe(
  Schema.decodeTo(Schema.Struct({ type: Schema.Literal("unknown"), rawType: Schema.String }), {
    decode: SchemaGetter.transform((delta) => ({ type: "unknown" as const, rawType: delta.type })),
    encode: SchemaGetter.forbidden(() => "Unknown Google Interactions deltas are decode-only"),
  }),
)
const Delta = Schema.Union([
  Schema.Struct({ type: Schema.Literal("text"), text: Schema.String }),
  // Citation/annotation metadata is outside this basic text surface.
  Schema.Struct({ type: Schema.Literal("text_annotation_delta") }),
  Schema.Struct({ type: Schema.Literal("arguments_delta"), arguments: Schema.String }),
  Schema.Struct({ type: Schema.Literal("thought_signature"), signature: Schema.String }),
  Schema.Struct({ type: Schema.Literal("thought_summary"), content: Text }),
  // Unknown output modalities must fail explicitly rather than disappearing from a successful response.
  UnknownDelta,
])
const Interaction = Schema.StructWithRest(
  Schema.Struct({
    id: Schema.optional(S"#;
