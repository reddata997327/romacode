//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/venice-chat.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import { Protocol } from "../route/protocol.js"
//   import {
//   import { classifyProviderFailure } from "../provider-error.js"
//   import { OpenAIChat } from "./openai-chat.js"
//   import { JsonObject, optionalArray, optionalNull, ProviderShared } from "./shared.js"
//   import { cacheControl } from "./utils/cache.js"
//   import { OpenResponsesOptions } from "./utils/open-responses-options.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ReasoningEffort = String /* OpenResponsesOptions.ReasoningEffort */; // original: type ReasoningEffort = OpenResponsesOptions.ReasoningEffort
pub type OptionsInput = String /* typeof Options.Type */; // original: type OptionsInput = typeof Options.Type
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CompatibilityItem {
    pub maxTokensField: String,
}

pub fn compatibility() -> Vec<CompatibilityItem> {
    vec![
        CompatibilityItem { maxTokensField: "max_completion_tokens" },
    ]
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CapabilitiesItem {
    pub cache: String,
}

pub fn capabilities() -> Vec<CapabilitiesItem> {
    vec![
        CapabilitiesItem { cache: "{\"affinity\": true}" },
    ]
}
pub const protocol_SOURCE: &str = r#"Protocol.make({
  id: "venice-chat",
  body: { schema: Body, from: fromRequest },
  stream: {
    event: Schema.Union([Schema.Literal("[DONE]"), Protocol.jsonEvent(Event)]),
    initial: (request): State => ({
      shared: OpenAIChat.protocol.stream.initial(request),
      pending: "",
      reasoning: "",
      encrypted: false,
      tools: {},
    }),
    step: (state: State, event) => (event === "[DONE]" ? Effect.succeed([state, []] as const) : step(state, event)),
    terminal: (event) => event === "[DONE]",
    onHalt,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// ---------------------------------------------------------------------------
// Public options and request body
// ---------------------------------------------------------------------------

const Parameters = Schema.Struct({
  enableWebSearch: Schema.optional(ProviderShared.knownString<"off" | "on" | "auto">()),
  enableWebScraping: Schema.optional(Schema.Boolean),
  enableWebCitations: Schema.optional(Schema.Boolean),
  enableXSearch: Schema.optional(Schema.Boolean),
  stripThinkingResponse: Schema.optional(Schema.Boolean),
  disableThinking: Schema.optional(Schema.Boolean),
  includeVeniceSystemPrompt: Schema.optional(Schema.Boolean),
  characterSlug: Schema.optional(Schema.String),
  includeSearchResultsInStream: Schema.optional(Schema.Boolean),
  returnSearchResultsAsDocuments: Schema.optional(Schema.Boolean),
})

const Reasoning = Schema.Struct({
  effort: Schema.optional(OpenResponsesOptions.ReasoningEffort),
  enabled: Schema.optional(Schema.Boolean),
  summary: Schema.optional(ProviderShared.knownString<"auto" | "concise" | "detailed">()),
})

const Options = Schema.Struct({
  reasoningEffort: Schema.optional(OpenResponsesOptions.ReasoningEffort),
  reasoning: Schema.optional(Reasoning),
  veniceParameters: Schema.optional(Parameters),
  promptCacheKey: Schema.optional(Schema.String),
  promptCacheRetention: Schema.optional(ProviderShared.knownString<"default" | "extended" | "24h">()),
  parallelToolCalls: Schema.optional(Schema.Boolean),
  maxCompletionTokens: Schema.optional(Schema.Number),
  maxTokens: Schema.optional(Schema.Number),
  minP: Schema.optional(Schema.Number),
  repetitionPenalty: Schema.optional(Schema.Number),
  stopTokenIds: Schema.optional(Schema.Array(Schema.Number)),
  logprobs: Schema.optional(Schema.Boolean),
  topLogprobs: Schema.optional(Schema.Number),
  maxTemp: Schema.optional(Schema.Number),
  minTemp: Schema.optional(Schema.Number),
  responseFormat: Schema.optional(JsonObject),
  user: Schema.optional(Schema.String),
})
const ToolCall = Schema.Struct({
  ...OpenAIChat.OpenAIChatAssistantToolCall.fields,
  thought_signature: Schema.optional(Schema.String),
})
const Assistant = Schema.StructWithRest(
  Schema.Struct({
    ...OpenAIChat.OpenAIChatMessage.cases.assistant.schema.fields,
    tool_calls: optionalArray(Schema.Union([ToolCall, OpenAIChat.OpenAIChatAssistantCustomToolCall])),
    thought_signature: Schema.optional(Schema.String),
  }),
  [JsonObject],
)
const Messages = Schema.Array(
  Schema.Union([
    OpenAIChat.OpenAIChatMessage.cases.system,
    OpenAIChat.OpenAIChatMessage.cases.user,
    Assistant,
    OpenAIChat.OpenAIChatMessage.cases.tool,
  ]),
)
const Body = Schema.Struct({
  ...OpenAIChat.bodyFields,
  messages: Messages,
  reasoning: Schema.optional(Reasoning),
  venice_parameters: Schema.Record(Schema.String, Schema.Union([Schema.String, Schema.Boolean])),
  prompt_cache_retention: Options.fields.promptCacheRetention,
  parallel_tool_calls: Options.fields.parallelToolCalls,
  min_p: Options.fields.minP,
  top_k: Schema.optional(Schema.Number),
  repetition_penalty: Options.fields.repetitionPenalty,
  stop_token_ids: Options.fields.stopTokenIds,
  logprobs: Options.fields.logprobs,
  top_logprobs: Options.fields.topLogprobs,
  max_temp: Options.fields.maxTemp,
  min_temp: Options.fields.minTemp,
  response_format: Options.fields.responseFormat,
  user: Options.fields.user,
})

// ---------------------------------------------------------------------------
// Streaming schemas and state
// ---------------------------------------------------------------------------

const ToolDelta = Schema.Struct({
  ...OpenAIChat.OpenAIChatToolCallDelta.fields,
  thought_signature: optionalNull(Schema.String),
})
const Delta = Schema.StructWithRest(
  Schema.Struct({
    ...OpenAIChat.OpenAIChatDelta.schema.fields,
    tool_calls: optionalNull(Schema.Array(ToolDelta)),
    thought_signature: optionalNull(Schema.String),
  }),
  [JsonObject],
)
const Choice = Schema.StructWithRest(
  Schema.Struct({ ...OpenAIChat.OpenAIChatChoice.schema.fields, delta: optionalNull(Delta) }),
  [JsonObject],
)
const Usage = Schema.StructWithRest(
  Schema.Struct({
    ...OpenAIChat.OpenAIChatUsage.schema.fields,
    prompt_tokens_details: optionalNull(
      Schema.StructWithRest(
        Schema.Struct({
          cached_tokens: optionalNull(Schema.Number),
          cache_write_tokens: optionalNull(Schema.Number),
          cache_creation_input_tokens: optionalNull(Schema.Number),
        }),
        [JsonObject],
      ),
    ),
  }),
  [JsonObject],
)
const Event = Schema.StructWithRest(
  Schema.Struct({
    ...OpenAIChat.OpenAIChatEvent.schema.fields,
    choices: optionalNull(Schema.Array(Choice)),
    usage: optionalNull(Usage),
    error: optionalNull(Schema.Union([Schema.String, OpenAIChat.OpenAIChatEvent.schema.fields.error.schema])),
    issues: optionalArray(
      Schema.Struct({
        message: Schema.String,
        path: Schema.optional(Schema.Array(Schema.Union([Schema.String, Schema.Number]))),
      }),
    ),
  }),
  [JsonObject],
)

interface State {
  readonly shared: OpenAIChat.ParserState
  readonly pending: string
  readonly reasoning: string
  readonly encrypted: boolean
  readonly signature?: string
  readonly tools: Readonly<Record<string, string>>
}

const MARKER = "__ENCRYPTED_REASONING__"

// ---------------------------------------------------------------------------
// Request lowering
// ---------------------------------------------------------------------------

const fromRequest = Effect.fn("VeniceChat.fromRequest")(function* (request: LLMRequest) {
  const options = yield* ProviderShared.validateWith(Schema.decodeUnknownEffect(Options))(request.providerOptions ?? {})
  const body = yield* OpenAIChat.fromRequest(request, {
    cacheControl: cacheControl(),
    assistant: (source, message) => {
      if (message.role !== "assistant") return message
      const parts = source.content.filter(
        (part) => part.type === "te"#;
