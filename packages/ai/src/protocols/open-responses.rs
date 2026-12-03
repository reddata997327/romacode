//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/open-responses.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Option, Schema } from "effect"
//   import type { Content } from "@romacode/schema/tool"
//   import { HttpTransport } from "../route/transport/index.js"
//   import { Protocol } from "../route/protocol.js"
//   import {
//   import type { Media } from "../media.js"
//   import {
//   import { classifyProviderFailure } from "../provider-error.js"
//   import { effortUpdate, resolveEffortUpdates } from "../effort-updates.js"
//   import { toolsUpdate } from "../tool-updates.js"
//   import { OpenResponsesOptions } from "./utils/open-responses-options.js"
//   import { Lifecycle } from "./utils/lifecycle.js"
//   import { ToolStream } from "./utils/tool-stream.js"
//   import { OpenAIFreeform } from "./openai-freeform.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const PATH: &str = "/responses";
pub const OpenResponsesInputText_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("input_text"),
  text: Schema.String,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const OpenResponsesInputImage_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("input_image"),
  image_url: Schema.String,
  detail: Schema.optional(Schema.String),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const OpenResponsesInputFile_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("input_file"),
  filename: Schema.optional(Schema.String),
  detail: Schema.optional(Schema.String),
  file_data: Schema.optional(Schema.String),
  file_url: Schema.optional(Schema.String),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type MediaInput = String /* Schema.Schema.Type<typeof MediaInput> */; // original: type MediaInput = Schema.Schema.Type<typeof MediaInput>
pub const OpenResponsesOutputText_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("output_text"),
  text: Schema.String,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MessagePhase_SOURCE: &str = r#"Schema.NullOr(Schema.Literals(["commentary", "final_answer"]))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MessageMetadata_SOURCE: &str = r#"Schema.Struct({
  itemId: Schema.optional(Schema.String),
  status: Schema.optional(Schema.String),
  phase: Schema.optional(MessagePhase),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const OpenResponsesReasoningItem_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("reasoning"),
  id: Schema.optionalKey(Schema.String),
  summary: Schema.Array(OpenResponsesReasoningSummaryText),
  encrypted_content: optionalNull(Schema.String),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const HostedToolItem_SOURCE: &str = r#"Schema.Union([
  OpenResponsesWebSearchCall,
  OpenResponsesFileSearchCall,
  OpenResponsesCodeInterpreterCall,
  OpenResponsesMCPCall,
])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type HostedToolItem = String /* Schema.Schema.Type<typeof HostedToolItem> */; // original: type HostedToolItem = Schema.Schema.Type<typeof HostedToolItem>
pub const CompactionItem_SOURCE: &str = r#"Schema.Struct({
  type: Schema.Literal("compaction"),
  id: optionalNull(Schema.String),
  encrypted_content: Schema.String,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ConfigurationUpdate_SOURCE: &str = r#"Schema.Struct({
  type: Schema.Literal("configuration_update"),
  reasoning: Schema.Struct({ effort: OpenResponsesOptions.ReasoningEffort }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ConfigurationUpdate = String /* Schema.Schema.Type<typeof ConfigurationUpdate> */; // original: type ConfigurationUpdate = Schema.Schema.Type<typeof ConfigurationUpdate>
pub const HostedToolReplay_SOURCE: &str = r#"Schema.StructWithRest(
  Schema.Struct({
    type: Schema.String,
    id: Schema.String,
  }),
  [JsonObject],
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type HostedToolReplayItem = String /* Schema.Schema.Type<typeof HostedToolReplay> */; // original: type HostedToolReplayItem = Schema.Schema.Type<typeof HostedToolReplay>
pub const Tool_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("function"),
  name: Schema.String,
  description: Schema.String,
  parameters: JsonObject,
  strict: Schema.optional(Schema.Boolean),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const CustomTool_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("custom"),
  name: Schema.String,
  description: Schema.String,
  format: Schema.Union([
    Schema.Struct({ type: Schema.tag("text") }),
    Schema.Struct({
      type: Schema.tag("grammar"),
      syntax: Schema.Literals(["lark", "regex"]),
      definition: Schema.String,
    }),
  ]),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const HostedTool_SOURCE: &str = r#"Schema.StructWithRest(
  Schema.Struct({
    type: Schema.String,
  }),
  [JsonObject],
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type HostedTool = String /* Schema.Schema.Type<typeof HostedTool> */; // original: type HostedTool = Schema.Schema.Type<typeof HostedTool>
pub const AdditionalTools_SOURCE: &str = r#"Schema.Struct({
  type: Schema.Literal("additional_tools"),
  role: Schema.Literal("developer"),
  tools: Schema.Array(Schema.Union([Tool, CustomTool, HostedTool])),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const InputItem_SOURCE: &str = r#"Schema.Union([
  CompactionItem,
  ConfigurationUpdate,
  AdditionalTools,
  Schema.Struct({ type: Schema.tag("message"), role: Schema.tag("system"), content: Schema.String }),
  Schema.Struct({ type: Schema.tag("message"), role: Schema.tag("developer"), content: Schema.String }),
  Schema.Struct({
    type: Schema.tag("message"),
    role: Schema.tag("user"),
    content: Schema.Array(OpenResponsesInputContent),
    id: Schema.optional(Schema.String),
    status: Schema.optional(Schema.String),
  }),
  Schema.Struct({
    type: Schema.tag("message"),
    id: Schema.optionalKey(Schema.String),
    role: Schema.tag("assistant"),
    content: Schema.Array(OpenResponsesOutputText),
    phase: Schema.optionalKey(MessagePhase),
    status: Schema.optional(Schema.String),
  }),
  OpenResponsesReasoningItem,
  Schema.Struct({
    type: Schema.tag("function_call"),
    id: Schema.optionalKey(Schema.String),
    call_id: Schema.String,
    name: Schema.String,
    namespace: Schema.optional(Schema.String),
    arguments: Schema.String,
  }),
  Schema.Struct({
    type: Schema.Literals(["function_call_output", "custom_tool_call_output"]),
    call_id: Schema.String,
    output: OpenResponsesFunctionCallOutput,
  }),
  Schema.Struct({
    type: Schema.tag("custom_tool_call"),
    id: Schema.optionalKey(Schema.String),
    call_id: Schema.String,
    name: Schema.String,
    input: Schema.String,
  }),
  HostedToolItem,
  HostedToolReplay,
])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ToolChoice_SOURCE: &str = r#"Schema.Union([
  Schema.Literals(["auto", "none", "required"]),
  NamedTool,
  Schema.Struct({
    type: Schema.tag("allowed_tools"),
    mode: Schema.Literals(["auto", "none", "required"]),
    tools: Schema.Array(NamedTool),
  }),
])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const coreFields_SOURCE: &str = r#"{
  model: Schema.String,
  input: Schema.Array(InputItem),
  instructions: Schema.optional(Schema.String),
  tools: optionalArray(Schema.Union([Tool, CustomTool, HostedTool])),
  tool_choice: Schema.optional(ToolChoice),
  store: Schema.optional(Schema.Boolean),
  metadata: Schema.optional(Schema.Record(Schema.String, Schema.String)),
  safety_identifier: Schema.optional(Schema.String),
  stream_options: Schema.optional(
    Schema.Struct({
      include_obfuscation: Schema.optional(Schema.Boolean),
    }),
  ),
  top_logprobs: Schema.optional(Schema.Int.check(Schema.isBetween({ minimum: 0, maximum: 20 }))),
  truncation: Schema.optional(OpenResponsesOptions.TruncationSchema),
  service_tier: Schema.optional(OpenResponsesOptions.ServiceTierSchema),
  prompt_cache_key: Schema.optional(Schema.String),
  include: optionalArray(OpenResponsesOptions.ResponseIncludableSchema),
  reasoning: Schema.optional(
    Schema.Struct({
      effort: Schema.optional(OpenResponsesOptions.ReasoningEffort),
      summary: Schema.optional(Schema.Literals(["auto", "concise", "detailed"])),
    }),
  ),
  text: Schema.optional(
    Schema.Struct({
      verbosity: Schema.optional(OpenResponsesOptions.TextVerbositySchema),
    }),
  ),
  max_output_tokens: Schema.optional(Schema.Number),
  max_tool_calls: Schema.optional(Schema.Int),
  parallel_tool_calls: Schema.optional(Schema.Boolean),
  temperature: Schema.optional(Schema.Number),
  top_p: Schema.optional(Schema.Number),
  presence_penalty: Sch ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const OpenResponsesBody_SOURCE: &str = r#"Schema.Struct({
  ...coreFields,
  stream: Schema.Literal(true),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type OpenResponsesBody = String /* Schema.Schema.Type<typeof OpenResponsesBody> */; // original: type OpenResponsesBody = Schema.Schema.Type<typeof OpenResponsesBody>
pub const OpenResponsesUsage_SOURCE: &str = r#"Schema.StructWithRest(
  Schema.Struct({
    input_tokens: lenient(Schema.Number),
    input_tokens_details: optionalNull(
      Schema.StructWithRest(
        Schema.Struct({
          cached_tokens: lenient(Schema.Number),
          cache_write_tokens: lenient(Schema.Number),
        }),
        [JsonObject],
      ),
    ),
    output_tokens: lenient(Schema.Number),
    output_tokens_details: optionalNull(
      Schema.StructWithRest(Schema.Struct({ reasoning_tokens: lenient(Schema.Number) }), [JsonObject]),
    ),
    total_tokens: lenient(Schema.Number),
  }),
  [JsonObject],
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const StreamItem_SOURCE: &str = r#"Schema.StructWithRest(
  Schema.Struct({
    type: Schema.String,
    id: optionalNullish(Schema.String),
    call_id: optionalNullish(Schema.String),
    name: optionalNullish(Schema.String),
    namespace: optionalNullish(Schema.String),
    arguments: optionalNullish(Schema.String),
    encrypted_content: optionalNull(Schema.String),
  }),
  [Schema.Record(Schema.String, Schema.Unknown)],
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type StreamItem = String /* Schema.Schema.Type<typeof StreamItem> */; // original: type StreamItem = Schema.Schema.Type<typeof StreamItem>
pub type OutputItem = String /* StreamItem & { readonly id: string } */; // original: type OutputItem = StreamItem & { readonly id: string }
pub const Event_SOURCE: &str = r#"withUntypedFrames(TypedEvent)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Event = String /* Schema.Schema.Type<typeof Event> */; // original: type Event = Schema.Schema.Type<typeof Event>
pub type NormalizedEvent = String /* Event & { readonly item?: OutputItem | null } */; // original: type NormalizedEvent = Event & { readonly item?: OutputItem | null }
pub const decodeChannelEvent_SOURCE: &str = r#"Schema.decodeUnknownEffect(Protocol.jsonEvent(Event))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProviderAdapter {
    pub id: String,
    pub name: String,
    pub nativeTool: Option<String /* (native: NonNullable<ToolDefinition["native"]>) => Effect.Effect<HostedTool, AIError> */>,
    pub lowerMedia: Option<String /* (input: { */>,
    pub part: MediaPart,
    pub media: String /* Media.Inline */,
    pub request: LLMRequest,
    pub restoreHostedToolItem: Option<String /* (item: unknown) => HostedToolReplayItem */>,
    pub lowerToolChanges: Option<String /* (changes: ToolChanges) => Effect.Effect<ReadonlyArray<OpenResponsesInputItem>, AIError> */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParserState {
    pub provider: String /* LLMRequest["model"]["provider"] */,
    pub completedCompactions: String /* ReadonlySet<string> */,
    pub id: String,
    pub name: String,
    pub providerMetadataKey: String,
    pub tools: String /* ToolStream.State<string> */,
    pub custom: String /* ReadonlyMap<string, OpenAIFreeform.Custom> */,
    pub hasFunctionCall: bool,
    pub lifecycle: String /* Lifecycle.State */,
    pub outputItems: String /* Readonly<Record<number, string>> */,
    pub reasoningItems: String /* Readonly<Record<string, ReasoningStreamItem>> */,
}
pub const lowerTool_SOURCE: &str = r#"Effect.fnUntraced(function* (protocolName: string, tool: ToolDefinition) {
  if (tool.native !== undefined)
    return yield* ProviderShared.invalidRequest(`${protocolName} does not support provider-native tool ${tool.name}`)
  return {
    type: "function" as const,
    name: tool.name,
    description: tool.description,
    parameters: tool.inputSchema,
    // The common tool definition does not currently express Responses strict-schema policy.
    strict: false,
  }
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const lowerCustomTool_SOURCE: &str = r#"(tool: ToolDefinition, custom: OpenAIFreeform.Custom) => {
  const grammar = OpenAIFreeform.grammar(custom)
  return {
    type: "custom" as const,
    name: tool.name,
    description: OpenAIFreeform.description(tool, custom),
    format: grammar ? { type: "grammar" as const, ...grammar } : { type: "text" as const },
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const lowerTools_SOURCE: &str = r#"(
  tools: ReadonlyArray<ToolDefinition>,
  adapter: ProviderAdapter,
  custom: ReadonlyMap<string, OpenAIFreeform.Custom>,
) =>
  Effect.forEach(
    tools,
    (tool): Effect.Effect<Schema.Schema.Type<typeof Tool | typeof CustomTool> | HostedTool, AIError> => {
      if (tool.native !== undefined && adapter.nativeTool) return adapter.nativeTool(tool.native)
      const definition = custom.get(tool.name)
      return definition ? Effect.succeed(lowerCustomTool(tool, definition)) : lowerTool(adapter.name, tool)
    },
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const namedTool_SOURCE: &str = r#"(name: string, custom: ReadonlyMap<string, OpenAIFreeform.Custom>) => ({
  type: custom.has(name) ? ("custom" as const) : ("function" as const),
  name,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const lowerToolChoice_SOURCE: &str = r#"(
  toolChoice: NonNullable<LLMRequest["toolChoice"]>,
  custom: ReadonlyMap<string, OpenAIFreeform.Custom>,
) =>
  ProviderShared.matchToolChoice(toolChoice, {
    auto: () => "auto" as const,
    none: () => "none" as const,
    required: () => "required" as const,
    tool: (toolName) => namedTool(toolName, custom),
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const lowerMessages_SOURCE: &str = r#"Effect.fnUntraced(function* (request: LLMRequest, adapter: ProviderAdapter) {
  const input: OpenResponsesInputItem[] = []
  const providerMetadataKey = metadataKey(request.model)
  const custom = OpenAIFreeform.tools(request)
  const pendingCommentaryRejected = rejectsPendingCommentary(request)
  const customTool = (part: ToolCallPart | ToolResultPart) =>
    part.namespace === undefined ? custom.get(part.name) : undefined

  for (const message of request.messages) {
    const rawMetadata =
      message.role === "user" || message.role === "assistant"
        ? message.providerMetadata?.[providerMetadataKey]
        : undefined
    const metadata = rawMetadata === undefined ? undefined : yield* decodeMessageMetadata(rawMetadata)
    if (message.role === "system") {
      const update = effortUpdate(message)
      if (update) {
        // Consecutive updates are rejected, so a newer one replaces its predecessor.
        const last = input.at(-1)
        if (last !== undefined && "type" in last && last.type === "configuration_update") input.pop()
        input.push({ type: "configuration_update", reasoning: { effort: update.effort ?? DEFAULT_EFFORT } })
        continue
      }
      // Planning folds every marker on routes whose protocol has no `toolUpdates`, so only adapters with
      // `lowerToolChanges` see one.
      const tools = toolsUpdate(message)
      if (tools && adapter.lowerToolChanges) {
        input.push(...(yield* adapter.lowerToolChanges(tools)))
        i ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const lowerConversation_SOURCE: &str = r#"Effect.fnUntraced(function* (request: LLMRequest, adapter: ProviderAdapter) {
  const system = ProviderShared.joinText(request.system)
  return {
    model: request.model.id,
    input: [
      ...(system ? [{ type: "message" as const, role: "developer" as const, content: system }] : []),
      ...(yield* lowerMessages(request, adapter)),
    ],
  }
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const lowerGeneration_SOURCE: &str = r#"(request: LLMRequest, options = OpenResponsesOptions.resolve(request)) => {
  const cacheKey = ProviderShared.promptCacheKey(request)
  const parallelToolCalls = resolveParallelToolCalls(request, options)
  return {
    stream: true as const,
    max_output_tokens: request.maxTokens,
    temperature: request.temperature,
    top_p: request.topP,
    presence_penalty: request.presencePenalty,
    frequency_penalty: request.frequencyPenalty,
    ...(options.store !== undefined ? { store: options.store } : {}),
    ...(options.metadata ? { metadata: options.metadata } : {}),
    ...(options.safetyIdentifier ? { safety_identifier: options.safetyIdentifier } : {}),
    ...(options.streamOptions?.includeObfuscation !== undefined
      ? { stream_options: { include_obfuscation: options.streamOptions.includeObfuscation } }
      : {}),
    ...(options.topLogprobs !== undefined ? { top_logprobs: options.topLogprobs } : {}),
    ...(cacheKey ? { prompt_cache_key: cacheKey } : {}),
    ...(options.include ? { include: options.include } : {}),
    ...(options.reasoningEffort || options.reasoningSummary
      ? { reasoning: { effort: options.reasoningEffort, summary: options.reasoningSummary } }
      : {}),
    ...(options.textVerbosity ? { text: { verbosity: options.textVerbosity } } : {}),
    ...(options.serviceTier ? { service_tier: options.serviceTier } : {}),
    ...(options.maxToolCalls !== undefined ? { max_tool_calls: options.maxToolCalls } : {}),
    ...(parallelToolCalls !== u ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const resolveParallelToolCalls_SOURCE: &str = r#"(request: LLMRequest, options = OpenResponsesOptions.resolve(request)) => {
  const configured = options.parallelToolCalls
  if (configured !== undefined) return configured
  const disabled = request.toolChoice?.disableParallelToolUse
  return disabled === undefined ? undefined : !disabled
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const allowedToolChoice_SOURCE: &str = r#"(
  options: OpenResponsesOptions.Resolved,
  custom: ReadonlyMap<string, OpenAIFreeform.Custom>,
) => {
  const allowed = options.allowedTools
  if (!allowed) return undefined
  return {
    type: "allowed_tools" as const,
    mode: allowed.mode,
    tools: allowed.toolNames.map((name) => namedTool(name, custom)),
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const fromRequestWithAdapter_SOURCE: &str = r#"Effect.fn("OpenResponses.fromRequestWithAdapter")(function* (
  request: LLMRequest,
  adapter: ProviderAdapter,
) {
  const definitions = ProviderShared.flattenTools(request.tools)
  const options = OpenResponsesOptions.resolve(request)
  const custom = OpenAIFreeform.tools(request)
  const updates = resolveEffortUpdates(request, options.reasoningEffort)
  return {
    ...(yield* lowerConversation(updates.request, adapter)),
    ...lowerGeneration(request, { ...options, reasoningEffort: updates.effort }),
    tools: definitions.length === 0 ? undefined : yield* lowerTools(definitions, adapter, custom),
    tool_choice:
      allowedToolChoice(options, custom) ??
      (request.toolChoice ? lowerToolChoice(request.toolChoice, custom) : undefined),
  }
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const fromRequest_SOURCE: &str = r#"(request: LLMRequest) => fromRequestWithAdapter(request, BASE_ADAPTER)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const mapUsage_SOURCE: &str = r#"(
  usage: OpenResponsesUsage | null | undefined,
  providerMetadataKey: string,
  ...frames: ReadonlyArray<unknown>
) => {
  if (!usage) return undefined
  const cached = usage.input_tokens_details?.cached_tokens
  const cacheWrite = usage.input_tokens_details?.cache_write_tokens
  const reasoning = usage.output_tokens_details?.reasoning_tokens
  const nonCached = ProviderShared.subtractTokens(usage.input_tokens, ProviderShared.sumTokens(cached, cacheWrite))
  return new Usage({
    inputTokens: usage.input_tokens,
    outputTokens: usage.output_tokens,
    nonCachedInputTokens: nonCached,
    cacheReadInputTokens: cached,
    cacheWriteInputTokens: cacheWrite,
    reasoningTokens: reasoning,
    totalTokens: ProviderShared.totalTokens(usage.input_tokens, usage.output_tokens, usage.total_tokens),
    ...ProviderShared.reportedBilling(usage, ...frames),
    providerMetadata: { [providerMetadataKey]: usage },
  })
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const metadataKey_SOURCE: &str = r#"(model: LLMRequest["model"]) => model.route.providerMetadataKey ?? "openresponses""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const providerMetadata_SOURCE: &str = r#"(state: ParserState, metadata: Record<string, unknown>): ProviderMetadata => ({
  [state.providerMetadataKey]: metadata,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type StepResult = String /* readonly [ParserState, ReadonlyArray<StreamEvent>] */; // original: type StepResult = readonly [ParserState, ReadonlyArray<StreamEvent>]
pub const terminal_SOURCE: &str = r#"(event: Event) => TERMINAL_TYPES.has(event.type)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const normalize_SOURCE: &str = r#"(state: Pick<ParserState, "outputItems">, input: Event): NormalizedEvent => ({
  ...input,
  item_id: input.item_id === undefined ? undefined : outputItemID(state, input),
  item: input.item ? resolveItem(state, input.item, input.output_index) : input.item,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const onReasoningDelta_SOURCE: &str = r#"(state: ParserState, event: Event, itemID: string): StepResult => {
  const item = state.reasoningItems[itemID]
  if (!event.delta || !item) return [state, NO_EVENTS]
  const index = event.summary_index ?? 0
  if (item.summaryParts[index] === "concluded") return [state, NO_EVENTS]
  const [started, emitted] = startReasoningSummaryPart(state, itemID, index)
  const current = started.reasoningItems[itemID]
  if (!current) return [started, emitted]
  const events: StreamEvent[] = [...emitted]
  return [
    {
      ...started,
      lifecycle: Lifecycle.reasoningDelta(started.lifecycle, events, `${itemID}:${index}`, event.delta),
      reasoningItems: {
        ...started.reasoningItems,
        [itemID]: { ...current, deltaIndexes: new Set([...current.deltaIndexes, index]) },
      },
    },
    events,
  ]
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const onReasoningDone_SOURCE: &str = r#"(state: ParserState, event: Event, itemID: string): StepResult => {
  const item = state.reasoningItems[itemID]
  if (!item || event.text === undefined) return [state, NO_EVENTS]
  const index = event.summary_index ?? 0
  if (item.deltaIndexes.has(index)) return [state, NO_EVENTS]
  return onReasoningDelta(state, { ...event, delta: event.text }, itemID)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const errorDetail_SOURCE: &str = r#"(event: Event) => {
  const raw = event.error ?? event.response?.error
  const nested = typeof raw === "string" ? { message: raw } : ProviderShared.isRecord(raw) ? raw : undefined
  return {
    message: asText(event.message) ?? asText(nested?.message),
    code: asText(event.code) ?? asText(nested?.code),
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const providerFailure_SOURCE: &str = r#"(event: Event, fallback: string, body = ProviderShared.encodeJson(event)) => {
  const detail = errorDetail(event)
  const summary = detail.message && detail.code ? `${detail.code}: ${detail.message}` : (detail.message ?? detail.code)
  const message = summary ?? (body === "{}" ? fallback : body)
  const status =
    typeof event.status === "number"
      ? event.status
      : typeof event.status_code === "number"
        ? event.status_code
        : undefined
  const reason =
    event.type === "error" &&
    event.error === undefined &&
    event.response === undefined &&
    summary === undefined &&
    status === undefined
      ? new ProviderInternalError({ message, body })
      : classifyProviderFailure({ message, status, rawBody: body })
  return new AIError({ reason })
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const step_SOURCE: &str = r#"(state: ParserState, event: NormalizedEvent) => {
  if (event.type === "response.output_text.delta" || event.type === "response.output_text.done") {
    if (event.item_id === undefined) return ProviderShared.eventError(state.id, `${event.type} is missing item_id`)
    return Effect.succeed(
      event.type === "response.output_text.delta"
        ? onOutputTextDelta(state, event, event.item_id)
        : onOutputTextDone(state, event, event.item_id),
    )
  }
  if (event.type === "response.refusal.delta" || event.type === "response.refusal.done") {
    const value = event.type === "response.refusal.delta" ? event.delta : event.refusal
    if (event.item_id === undefined || typeof value !== "string")
      return ProviderShared.eventError(state.id, `${event.type} is malformed`)
    return Effect.succeed(
      event.type === "response.refusal.delta"
        ? onOutputTextDelta(state, event, event.item_id)
        : onOutputTextDone(state, { ...event, text: value }, event.item_id),
    )
  }
  if (event.type === "response.reasoning.delta" || event.type === "response.reasoning_summary_text.delta") {
    if (event.item_id === undefined) return ProviderShared.eventError(state.id, `${event.type} is missing item_id`)
    return Effect.succeed(onReasoningDelta(state, event, event.item_id))
  }
  if (
    event.type === "response.reasoning.done" ||
    event.type === "response.reasoning_summary_text.done" ||
    event.type === "response.reasoning_text.done"
  ) {
    if (event.item_ ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const initial_SOURCE: &str = r#"(request: LLMRequest, adapter: ProviderAdapter = BASE_ADAPTER): ParserState => ({
  provider: request.model.provider,
  completedCompactions: new Set<string>(),
  id: adapter.id,
  name: adapter.name,
  providerMetadataKey: metadataKey(request.model),
  hasFunctionCall: false,
  tools: ToolStream.empty<string>(),
  custom: OpenAIFreeform.tools(request),
  lifecycle: Lifecycle.initial(),
  outputItems: {},
  message: undefined,
  reasoningItems: {},
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const protocol_SOURCE: &str = r#"Protocol.make({
  id: ADAPTER,
  body: {
    schema: OpenResponsesBody,
    from: fromRequest,
  },
  stream: {
    event: Protocol.jsonEvent(Event),
    initial,
    step: (state: ParserState, event: Event) => step(state, normalize(state, event)),
    terminal,
  },
  // Not every Open Responses server accepts `configuration_update`, so only models that opt in get it.
  supportsEffortUpdates: (request) => request.model.capabilities?.reasoning?.updates === true,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const httpTransport_SOURCE: &str = r#"HttpTransport.sseJson.with<OpenResponsesBody>()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const ADAPTER = "open-responses"
const NAME = "Open Responses"
// =============================================================================
// Request Body Schema
// =============================================================================
const OpenResponsesInputVideo = Schema.Struct({
  type: Schema.tag("input_video"),
  video_url: Schema.String,
})
const MediaInput = Schema.Union([OpenResponsesInputImage, OpenResponsesInputFile, OpenResponsesInputVideo])
const OpenResponsesInputContent = Schema.Union([OpenResponsesInputText, MediaInput])

type MessagePhase = Schema.Schema.Type<typeof MessagePhase>

const messagePhase = (value: unknown): MessagePhase | undefined => {
  if (value === null || value === "commentary" || value === "final_answer") return value
  return undefined
}

const OpenResponsesReasoningSummaryText = Schema.Struct({
  type: Schema.tag("summary_text"),
  text: Schema.String,
})

const OpenResponsesWebSearchCall = Schema.StructWithRest(
  Schema.Struct({
    type: Schema.tag("web_search_call"),
    id: Schema.String,
    status: Schema.optional(Schema.String),
    action: optionalNull(JsonObject),
  }),
  [JsonObject],
)

const OpenResponsesFileSearchCall = Schema.StructWithRest(
  Schema.Struct({
    type: Schema.tag("file_search_call"),
    id: Schema.String,
    status: Schema.optional(Schema.String),
    queries: Schema.optional(Schema.Array(Schema.String)),
    results: optionalNull(Schema.Array(JsonObject)),
  }),
  [JsonObject],
)

const OpenResponsesCodeInterpreterCall = Schema.StructWithRest(
  Schema.Struct({
    type: Schema.tag("code_interpreter_call"),
    id: Schema.String,
    status: Schema.optional(Schema.String),
    code: optionalNull(Schema.String),
    container_id: optionalNull(Schema.String),
    outputs: optionalNull(Schema.Array(JsonObject)),
  }),
  [JsonObject],
)

const OpenResponsesMCPCall = Schema.StructWithRest(
  Schema.Struct({
    type: Schema.tag("mcp_call"),
    id: Schema.String,
    status: Schema.optional(Schema.String),
    server_label: Schema.optional(Schema.String),
    name: Schema.optional(Schema.String),
    arguments: Schema.optional(Schema.String),
    output: optionalNull(Schema.String),
    error: Schema.optional(Schema.Unknown),
  }),
  [JsonObject],
)

// `function_call_output.output` accepts either a plain string or an ordered
// array of content items so tools can return images and files in addition to text.
// https://www.openresponses.org/reference
const OpenResponsesFunctionCallOutputContent = Schema.Union([
  OpenResponsesInputText,
  OpenResponsesInputImage,
  OpenResponsesInputFile,
  OpenResponsesInputVideo,
])

const OpenResponsesFunctionCallOutput = Schema.Union([
  Schema.String,
  Schema.Array(OpenResponsesFunctionCallOutputContent),
])

// Kept out of the baseline `InputItem` union: only the OpenAI extension accepts it.
const NamedTool = Schema.Struct({ type: Schema.Literals(["function", "custom"]), name: Schema.String })

// Tools added mid-conversation. Only the OpenAI extension lowers it; other hosts fold tool updates.
type OpenResponsesInputItem = Schema.Schema.Type<typeof InputItem>

// Mutable counterpart of the schema reasoning item so `lowerMessages` can fold
// multiple streamed summary parts into the same item before flushing.
type OpenResponsesReasoningInput = {
  type: "reasoning"
  id?: string
  summary: Array<{ type: "summary_text"; text: string }>
  encrypted_content?: string | null
}
// Fields shared between the HTTP body and the WebSocket `response.create`
// message. The HTTP body adds `stream: true`; the WebSocket message adds
// `type: "response.create"`. Defining the shared shape once keeps the two
// transports in sync without a destructure-and-strip dance.
type OpenResponsesUsage = Schema.Schema.Type<typeof OpenResponsesUsage>

// The spec requires `id` on every output item, but some gateways drop it from
// later item events (Bedrock Mantle renames it to `item_id` on
// `output_item.done` and `response.completed.output`). Decode it as optional
// and let `normalize` recover or mint it once before the parser runs.
// https://www.openresponses.org/specification#extending-items
// Responses-compatible providers put error details at the top level, under `error`, or under
// `response.error`, and gateways reshape them freely: strings, numeric codes, extra fields. Those
// fields decode as opaque values and `errorDetail` reads them defensively, so an error frame can
// only fail on invalid JSON and otherwise always classifies with the raw body as the fallback.
// https://www.openresponses.org/specification
const asText = (value: unknown) =>
  typeof value === "string" && value.length > 0 ? value : typeof value === "number" ? String(value) : undefined

const TypedEvent = Schema.StructWithRest(
  Schema.Struct({
    type: Schema.String,
    delta: optionalNullish(Schema.String),
    arguments: optionalNullish(Schema.String),
    text: optionalNullish(Schema.String),
    // Kept strict: item-scoped events always carry an id, so null means a broken stream.
    item_id: Schema.optional(Schema.String),
    output_index: optionalNullish(Schema.Number),
    summary_index: optionalNullish(Schema.Number),
    // OutputItemAdded/Done permit a null item in the Open Responses OpenAPI schema.
    item: optionalNull(StreamItem),
    response: optionalNullish(
      Schema.StructWithRest(
        Schema.Struct({
          id: optionalNullish(Schema.String),
          service_tier: optionalNull(Schema.String),
          incomplete_details: optionalNull(Schema.Struct({ reason: optionalNullish(Schema.String) })),
          output: optionalNullish(Schema.Array(StreamItem)),
          usage: optionalNull(OpenResponsesUsage),
          error: Schema.optional(Schema.Unknown),
        }),
        [Schema.Record(Schema.String, Schema.Unknown)],
      ),
    ),
    code: Schema.optional(Schema.Unknown),
    message: Schema.optional(Schema.Unknown),
    error: Schema.optional(Schema.Unknown),
    status: Sc"#;
