//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/mistral-chat.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import { Auth } from "../route/auth.js"
//   import { Route } from "../route/client.js"
//   import { Endpoint } from "../route/endpoint.js"
//   import { Framing } from "../route/framing.js"
//   import { Protocol } from "../route/protocol.js"
//   import { HttpTransport } from "../route/transport/index.js"
//   import {
//   import { classifyProviderFailure } from "../provider-error.js"
//   import { JsonObject, optionalArray, optionalNull, ProviderShared } from "./shared.js"
//   import { Lifecycle } from "./utils/lifecycle.js"
//   import { MistralToolID } from "./utils/mistral-tool-id.js"
//   import { ToolStream } from "./utils/tool-stream.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DEFAULT_BASE_URL: &str = "https://api.mistral.ai/v1";
pub const PATH: &str = "/chat/completions";
pub type ReasoningEffort = String /* typeof ReasoningEffort.Type */; // original: type ReasoningEffort = typeof ReasoningEffort.Type
pub type ProviderOptionsInput = String /* typeof MistralOptions.Type & { readonly [key: string]: unknown } */; // original: type ProviderOptionsInput = typeof MistralOptions.Type & { readonly [key: string]: unknown }
pub const MistralBody_SOURCE: &str = r#"Schema.Struct({
  model: Schema.String,
  messages: Schema.Array(MistralMessage),
  tools: optionalArray(MistralTool),
  tool_choice: Schema.optional(
    Schema.Union([
      Schema.Literals(["auto", "none", "any"]),
      Schema.Struct({ type: Schema.Literal("function"), function: Schema.Struct({ name: Schema.String }) }),
    ]),
  ),
  stream: Schema.Literal(true),
  max_tokens: Schema.optional(Schema.Number),
  random_seed: Schema.optional(Schema.Number),
  temperature: Schema.optional(Schema.Number),
  top_p: Schema.optional(Schema.Number),
  frequency_penalty: Schema.optional(Schema.Number),
  presence_penalty: Schema.optional(Schema.Number),
  stop: optionalArray(Schema.String),
  prompt_cache_key: Schema.optional(Schema.String),
  safe_prompt: Schema.optional(Schema.Boolean),
  document_image_limit: Schema.optional(Schema.Number),
  document_page_limit: Schema.optional(Schema.Number),
  parallel_tool_calls: Schema.optional(Schema.Boolean),
  reasoning_effort: Schema.optional(Schema.String),
  prompt_mode: Schema.optional(Schema.Literal("reasoning")),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type MistralBody = String /* Schema.Schema.Type<typeof MistralBody> */; // original: type MistralBody = Schema.Schema.Type<typeof MistralBody>
pub const fromRequest_SOURCE: &str = r#"Effect.fn("MistralChat.fromRequest")(function* (request: LLMRequest) {
  const options = yield* ProviderShared.validateWith(Schema.decodeUnknownEffect(MistralOptions))(
    request.providerOptions ?? {},
  )
  if (options.reasoningEffort !== undefined && options.promptMode !== undefined)
    return yield* ProviderShared.invalidRequest(
      "Mistral Chat reasoningEffort and promptMode provider options are mutually exclusive",
    )
  const toolChoice = request.toolChoice
    ? ProviderShared.matchToolChoice(request.toolChoice, {
        auto: () => "auto" as const,
        none: () => "none" as const,
        required: () => "any" as const,
        tool: (name) => ({ type: "function" as const, function: { name } }),
      })
    : undefined
  return {
    model: request.model.id,
    messages: yield* lowerMessages(request),
    tools: request.tools.length > 0 ? ProviderShared.flattenTools(request.tools).map(lowerTool) : undefined,
    tool_choice: toolChoice,
    stream: true as const,
    max_tokens: request.maxTokens,
    random_seed: request.seed,
    temperature: request.temperature,
    top_p: request.topP,
    frequency_penalty: request.frequencyPenalty,
    presence_penalty: request.presencePenalty,
    stop: request.stop,
    prompt_cache_key: ProviderShared.sendsPromptCacheKey(request)
      ? (options.promptCacheKey ?? request.affinity)
      : undefined,
    safe_prompt: options.safePrompt,
    document_image_limit: options.documentImageLimit,
    document_page_li ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParserState {
    pub tools: String /* ToolStream.State<ToolKey> */,
    pub pendingTools: String /* Partial<Record<ToolKey, PendingTool>> */,
    pub toolIDs: String /* ReadonlyMap<string, string> */,
    pub usedToolIDs: String /* ReadonlySet<string> */,
    pub completedTools: String /* ReadonlyArray<StreamEvent> */,
    pub latestToolKey: Option<ToolKey>,
    pub generatedTools: f64,
    pub lifecycle: String /* Lifecycle.State */,
    pub active: Option<ActiveContent>,
    // vendored from @ai-sdk/mistral@3.0.51 patch: start reasoning on the first thinking delta even with no text and end it with this merged chunk as providerMetadata
    pub activeThinking: Option<MistralThinkChunk>,
    pub nextContent: f64,
    pub usage: Option<Usage>,
    pub finish: Option<FinishDetails>,
}
pub const protocol_SOURCE: &str = r#"Protocol.make({
  id: ADAPTER,
  body: { schema: MistralBody, from: fromRequest },
  stream: {
    event: MistralStreamEvent,
    initial: (): ParserState => ({
      tools: ToolStream.empty<ToolKey>(),
      pendingTools: {},
      toolIDs: new Map(),
      usedToolIDs: new Set(),
      completedTools: [],
      generatedTools: 0,
      lifecycle: Lifecycle.initial(),
      nextContent: 0,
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
pub const httpTransport_SOURCE: &str = r#"HttpTransport.sseJson.with<MistralBody>().with({ framing })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const route_SOURCE: &str = r#"Route.make({
  id: ADAPTER,
  provider: "mistral",
  providerMetadataKey: "mistral",
  protocol,
  endpoint: Endpoint.path(PATH, { baseURL: DEFAULT_BASE_URL }),
  auth: Auth.none,
  transport: httpTransport,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

/// One thinking content unit inside a native Mistral `thinking` chunk: plain
/// text plus the `tool_reference` and `reference` units Mistral may emit.
// vendored from @ai-sdk/mistral@3.0.51 patch: thinking units widen from text-only to text, tool_reference and reference, with closed and signature on the chunk
#[derive(Debug, Clone, PartialEq)]
pub enum MistralThinkingUnit {
    Text { text: String },
    ToolReference {
        tool: String,
        title: String,
        url: Option<String>,
        favicon: Option<String>,
        description: Option<String>,
    },
    Reference { reference_ids: Vec<String /* string | number */> },
}

/// Native Mistral `thinking` chunk with the `closed` flag and `signature`
/// needed to replay reasoning verbatim on later turns.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MistralThinkChunk {
    pub thinking: Vec<MistralThinkingUnit>,
    pub closed: Option<bool>,
    pub signature: Option<String>,
}

/// Reasoning part built from a `thinking` chunk; the raw chunk rides along as
/// provider metadata so its signature survives the round trip.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MistralReasoningPart {
    pub text: String,
    pub thinking: Option<MistralThinkChunk>,
}

pub fn extract_reasoning_content(thinking: &[MistralThinkingUnit]) -> String {
    thinking
        .iter()
        .filter_map(|unit| match unit {
            MistralThinkingUnit::Text { text } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

// vendored from @ai-sdk/mistral@3.0.51 patch: emit reasoning parts even when the thinking text is empty, attaching the raw chunk as providerMetadata
pub fn reasoning_part_from_thinking(chunk: &MistralThinkChunk) -> MistralReasoningPart {
    MistralReasoningPart {
        text: extract_reasoning_content(&chunk.thinking),
        thinking: Some(chunk.clone()),
    }
}

// vendored from @ai-sdk/mistral@3.0.51 patch: fold streaming thinking chunks so the latest closed flag and signature survive to reasoning-end
pub fn merge_thinking(current: Option<MistralThinkChunk>, next: MistralThinkChunk) -> MistralThinkChunk {
    match current {
        None => next,
        Some(mut current) => {
            current.thinking.extend(next.thinking);
            if next.closed.is_some() {
                current.closed = next.closed;
            }
            if next.signature.is_some() {
                current.signature = next.signature;
            }
            current
        }
    }
}

/// One structured assistant content entry: plain text or a native thinking chunk.
#[derive(Debug, Clone, PartialEq)]
pub enum MistralAssistantContent {
    Text { text: String },
    Thinking(MistralThinkChunk),
}

/// Lowered assistant message body: the flat string form, or the structured
/// array used when native reasoning is replayed.
#[derive(Debug, Clone, PartialEq)]
pub enum MistralAssistantMessageBody {
    Text(String),
    Structured(Vec<MistralAssistantContent>),
}

/// Accumulator for the assistant branch of message lowering: `text` keeps the
/// flat form, native thinking chunks switch the message to structured content.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AssistantMessageLowering {
    pub text: String,
    pub structured: Vec<MistralAssistantContent>,
    pub hasNativeReasoning: bool,
}

impl AssistantMessageLowering {
    pub fn push_text(&mut self, text: &str) {
        self.text.push_str(text);
        self.structured
            .push(MistralAssistantContent::Text { text: text.to_string() });
    }

    // vendored from @ai-sdk/mistral@3.0.51 patch: replay the native thinking chunk from provider options instead of inlining reasoning as text
    pub fn push_reasoning(&mut self, text: &str, native: Option<&MistralThinkChunk>) {
        self.text.push_str(text);
        match native {
            Some(chunk) => {
                self.hasNativeReasoning = true;
                self.structured
                    .push(MistralAssistantContent::Thinking(chunk.clone()));
            }
            None => self
                .structured
                .push(MistralAssistantContent::Text { text: text.to_string() }),
        }
    }

    pub fn content(self) -> MistralAssistantMessageBody {
        if self.hasNativeReasoning {
            MistralAssistantMessageBody::Structured(self.structured)
        } else {
            MistralAssistantMessageBody::Text(self.text)
        }
    }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const ADAPTER = "mistral-chat"
const DONE = "[DONE]" as const
const MistralTextContent = Schema.Struct({
  type: Schema.Literal("text"),
  text: Schema.String,
})

const MistralThinkingUnit = Schema.StructWithRest(
  Schema.Struct({
    type: Schema.optional(Schema.String),
    text: Schema.optional(Schema.String),
  }),
  [Schema.Record(Schema.String, Schema.Unknown)],
)
type MistralThinkingUnit = Schema.Schema.Type<typeof MistralThinkingUnit>

const MistralThinkingContent = Schema.StructWithRest(
  Schema.Struct({
    type: Schema.Literal("thinking"),
    thinking: Schema.Array(MistralThinkingUnit),
  }),
  [Schema.Record(Schema.String, Schema.Unknown)],
)
type MistralThinkingContent = Schema.Schema.Type<typeof MistralThinkingContent>
const isMistralThinkingContent = Schema.is(MistralThinkingContent)

const MistralUserContent = Schema.Union([
  MistralTextContent,
  Schema.Struct({ type: Schema.Literal("image_url"), image_url: Schema.String }),
  Schema.Struct({ type: Schema.Literal("document_url"), document_url: Schema.String }),
])
type MistralUserContent = Schema.Schema.Type<typeof MistralUserContent>

const MistralAssistantToolCall = Schema.Struct({
  id: Schema.String,
  type: Schema.Literal("function"),
  function: Schema.Struct({ name: Schema.String, arguments: Schema.String }),
})
type MistralAssistantToolCall = Schema.Schema.Type<typeof MistralAssistantToolCall>

const MistralMessage = Schema.Union([
  Schema.Struct({
    role: Schema.Literal("system"),
    content: Schema.Union([Schema.String, Schema.Array(MistralTextContent)]),
  }),
  Schema.Struct({
    role: Schema.Literal("user"),
    content: Schema.Union([Schema.String, Schema.Array(MistralUserContent)]),
  }),
  Schema.Struct({
    role: Schema.Literal("assistant"),
    content: Schema.Union([Schema.String, Schema.Array(Schema.Union([MistralTextContent, MistralThinkingContent]))]),
    tool_calls: optionalArray(MistralAssistantToolCall),
    prefix: Schema.optional(Schema.Literal(true)),
  }),
  Schema.Struct({
    role: Schema.Literal("tool"),
    tool_call_id: Schema.String,
    name: Schema.String,
    content: Schema.Union([Schema.String, Schema.Array(MistralUserContent)]),
  }),
]).pipe(Schema.toTaggedUnion("role"))
type MistralMessage = Schema.Schema.Type<typeof MistralMessage>

const MistralTool = Schema.Struct({
  type: Schema.Literal("function"),
  function: Schema.Struct({
    name: Schema.String,
    description: Schema.String,
    parameters: JsonObject,
    strict: Schema.Literal(false),
  }),
})
type MistralTool = Schema.Schema.Type<typeof MistralTool>

const ReasoningEffort = ProviderShared.knownString<"none" | "minimal" | "low" | "medium" | "high" | "xhigh">()
const MistralOptions = Schema.Struct({
  safePrompt: Schema.optional(Schema.Boolean),
  documentImageLimit: Schema.optional(Schema.Number),
  documentPageLimit: Schema.optional(Schema.Number),
  parallelToolCalls: Schema.optional(Schema.Boolean),
  reasoningEffort: Schema.optional(ReasoningEffort),
  promptMode: Schema.optional(Schema.Literal("reasoning")),
  promptCacheKey: Schema.optional(Schema.String),
})
const MistralUsageDetails = Schema.StructWithRest(Schema.Struct({ cached_tokens: optionalNull(Schema.Number) }), [
  Schema.Record(Schema.String, Schema.Unknown),
])

const MistralUsage = Schema.StructWithRest(
  Schema.Struct({
    prompt_tokens: optionalNull(Schema.Number),
    completion_tokens: optionalNull(Schema.Number),
    total_tokens: optionalNull(Schema.Number),
    num_cached_tokens: optionalNull(Schema.Number),
    prompt_token_details: optionalNull(MistralUsageDetails),
    prompt_tokens_details: optionalNull(MistralUsageDetails),
  }),
  [Schema.Record(Schema.String, Schema.Unknown)],
)

const MistralOutputContent = Schema.StructWithRest(
  Schema.Struct({
    type: Schema.String,
    text: optionalNull(Schema.String),
    thinking: optionalNull(Schema.Unknown),
  }),
  [Schema.Record(Schema.String, Schema.Unknown)],
)
type MistralOutputContent = Schema.Schema.Type<typeof MistralOutputContent>

const MistralToolDelta = Schema.Struct({
  index: optionalNull(Schema.Number),
  id: optionalNull(Schema.String),
  function: optionalNull(
    Schema.Struct({
      name: optionalNull(Schema.String),
      arguments: optionalNull(Schema.Union([Schema.String, JsonObject])),
    }),
  ),
})
type MistralToolDelta = Schema.Schema.Type<typeof MistralToolDelta>

const MistralChoice = Schema.StructWithRest(
  Schema.Struct({
    delta: optionalNull(
      Schema.StructWithRest(
        Schema.Struct({
          content: optionalNull(Schema.Union([Schema.String, Schema.Array(MistralOutputContent)])),
          tool_calls: optionalNull(Schema.Array(MistralToolDelta)),
        }),
        [Schema.Record(Schema.String, Schema.Unknown)],
      ),
    ),
    finish_reason: optionalNull(Schema.String),
  }),
  [Schema.Record(Schema.String, Schema.Unknown)],
)

const MistralError = Schema.StructWithRest(
  Schema.Struct({
    message: Schema.String,
    code: optionalNull(Schema.Union([Schema.String, Schema.Number])),
  }),
  [Schema.Record(Schema.String, Schema.Unknown)],
)

const MistralEvent = Schema.StructWithRest(
  Schema.Struct({
    choices: optionalNull(Schema.Array(MistralChoice)),
    usage: optionalNull(MistralUsage),
    error: optionalNull(MistralError),
  }),
  [Schema.Record(Schema.String, Schema.Unknown)],
)
type MistralEvent = Schema.Schema.Type<typeof MistralEvent>
const MistralStreamEvent = Schema.Union([Schema.Literal(DONE), Protocol.jsonEvent(MistralEvent)])

const lowerMedia = Effect.fnUntraced(function* (part: MediaPart) {
  const mime = part.media.mediaType.toLowerCase()
  const url =
    ProviderShared.mediaUrl(part.media) ??
    (yield* ProviderShared.requireInlineMedia("Mistral Chat", part.media)).dataUrl
  if (mime.startsWith("image/")) return { type: "image_url" as const, image_url: url }
  if (mime === "application/pdf") return { type: "document_url" as const, document_url: url }
  return yield* ProviderShared.invalidRe"#;
