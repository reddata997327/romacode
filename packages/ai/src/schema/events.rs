//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/schema/events.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { LLM } from "@romacode/schema/llm"
//   import { ContentBlockID, ToolCallID } from "./ids.js"
//   import {
//   import { ProviderMetadata } from "./options.js"
//   import { Media } from "../media.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const FinishReason_SOURCE: &str = r#"LLM.FinishReason"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type FinishReason = String /* Schema.Schema.Type<typeof FinishReason> */; // original: type FinishReason = Schema.Schema.Type<typeof FinishReason>
#[derive(Debug, Clone, Default)]
pub struct Usage {
}

impl Usage {
}
pub type UsageInput = String /* Usage | ConstructorParameters<typeof Usage>[0] */; // original: type UsageInput = Usage | ConstructorParameters<typeof Usage>[0]
pub const MediaUsage_SOURCE: &str = r#"Schema.Union([
  Schema.Struct({
    type: Schema.Literal("tokens"),
    input: Schema.optional(Schema.Number),
    output: Schema.optional(Schema.Number),
    total: Schema.optional(Schema.Number),
    details: Schema.optional(Schema.Record(Schema.String, Schema.Unknown)),
  }),
  Schema.Struct({ type: Schema.Literal("seconds"), seconds: Schema.Number }),
  Schema.Struct({ type: Schema.Literal("characters"), characters: Schema.Number }),
  Schema.Struct({ type: Schema.Literal("credits"), credits: Schema.Number }),
  Schema.Struct({ type: Schema.Literal("compute"), seconds: Schema.Number }),
])
  .pipe(Schema.toTaggedUnion("type"))
  .annotate({ identifier: "AI.MediaUsage" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type MediaUsage = String /* Schema.Schema.Type<typeof MediaUsage> */; // original: type MediaUsage = Schema.Schema.Type<typeof MediaUsage>
pub const tokenUsage_SOURCE: &str = r#"(counts: {
  readonly input?: number
  readonly output?: number
  readonly total?: number
  readonly details?: Record<string, unknown>
}): MediaUsage | undefined =>
  counts.input === undefined && counts.output === undefined && counts.total === undefined
    ? undefined
    : { type: "tokens", ...counts }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default)]
pub struct CompactionResponse {
}

impl CompactionResponse {
}
#[derive(Debug, Clone, Default)]
pub struct CompactionCheckpointResponse {
}

impl CompactionCheckpointResponse {
    // Original TypeScript signature (returns part is CompactionPart &).
    pub fn pipe(_Schema_refine_________part: String) {
        // pipe(
        //     Schema.refine(
        //       (part): part is CompactionPart & { readonly encrypted: string; readonly text?: never
    }
}
pub const StepStart_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("step-start"),
  index: Schema.Number,
}).annotate({ identifier: "AI.Event.StepStart" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type StepStart = String /* Schema.Schema.Type<typeof StepStart> */; // original: type StepStart = Schema.Schema.Type<typeof StepStart>
pub const TextStart_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("text-start"),
  id: ContentBlockID,
  providerMetadata: Schema.optional(ProviderMetadata),
}).annotate({ identifier: "AI.Event.TextStart" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type TextStart = String /* Schema.Schema.Type<typeof TextStart> */; // original: type TextStart = Schema.Schema.Type<typeof TextStart>
pub const TextDelta_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("text-delta"),
  id: ContentBlockID,
  text: Schema.String,
  providerMetadata: Schema.optional(ProviderMetadata),
}).annotate({ identifier: "AI.Event.TextDelta" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type TextDelta = String /* Schema.Schema.Type<typeof TextDelta> */; // original: type TextDelta = Schema.Schema.Type<typeof TextDelta>
pub const TextEnd_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("text-end"),
  id: ContentBlockID,
  /** Authoritative complete value"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type TextEnd = String /* Schema.Schema.Type<typeof TextEnd> */; // original: type TextEnd = Schema.Schema.Type<typeof TextEnd>
pub const ReasoningStart_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("reasoning-start"),
  id: ContentBlockID,
  providerMetadata: Schema.optional(ProviderMetadata),
}).annotate({ identifier: "AI.Event.ReasoningStart" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ReasoningStart = String /* Schema.Schema.Type<typeof ReasoningStart> */; // original: type ReasoningStart = Schema.Schema.Type<typeof ReasoningStart>
pub const ReasoningDelta_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("reasoning-delta"),
  id: ContentBlockID,
  text: Schema.String,
  providerMetadata: Schema.optional(ProviderMetadata),
}).annotate({ identifier: "AI.Event.ReasoningDelta" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ReasoningDelta = String /* Schema.Schema.Type<typeof ReasoningDelta> */; // original: type ReasoningDelta = Schema.Schema.Type<typeof ReasoningDelta>
pub const ReasoningEnd_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("reasoning-end"),
  id: ContentBlockID,
  /** Authoritative complete value"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ReasoningEnd = String /* Schema.Schema.Type<typeof ReasoningEnd> */; // original: type ReasoningEnd = Schema.Schema.Type<typeof ReasoningEnd>
pub const ToolInputStart_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("tool-input-start"),
  id: ToolCallID,
  name: Schema.String,
  namespace: Schema.optional(Schema.String),
  providerExecuted: Schema.optional(Schema.Boolean),
  providerMetadata: Schema.optional(ProviderMetadata),
}).annotate({ identifier: "AI.Event.ToolInputStart" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ToolInputStart = String /* Schema.Schema.Type<typeof ToolInputStart> */; // original: type ToolInputStart = Schema.Schema.Type<typeof ToolInputStart>
pub const ToolInputDelta_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("tool-input-delta"),
  id: ToolCallID,
  name: Schema.String,
  namespace: Schema.optional(Schema.String),
  text: Schema.String,
  /** Best-effort parse of all input fragments received through this delta. */
  input: Schema.optional(Schema.Unknown),
}).annotate({ identifier: "AI.Event.ToolInputDelta" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ToolInputDelta = String /* Schema.Schema.Type<typeof ToolInputDelta> */; // original: type ToolInputDelta = Schema.Schema.Type<typeof ToolInputDelta>
pub const ToolInputEnd_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("tool-input-end"),
  id: ToolCallID,
  name: Schema.String,
  namespace: Schema.optional(Schema.String),
  providerMetadata: Schema.optional(ProviderMetadata),
}).annotate({ identifier: "AI.Event.ToolInputEnd" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ToolInputEnd = String /* Schema.Schema.Type<typeof ToolInputEnd> */; // original: type ToolInputEnd = Schema.Schema.Type<typeof ToolInputEnd>
pub const ToolInputError_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("tool-input-error"),
  id: ToolCallID,
  name: Schema.String,
  namespace: Schema.optional(Schema.String),
  raw: Schema.String,
}).annotate({ identifier: "AI.Event.ToolInputError" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ToolInputError = String /* Schema.Schema.Type<typeof ToolInputError> */; // original: type ToolInputError = Schema.Schema.Type<typeof ToolInputError>
pub const ToolCall_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("tool-call"),
  id: ToolCallID,
  name: Schema.String,
  namespace: Schema.optional(Schema.String),
  input: Schema.Unknown,
  providerExecuted: Schema.optional(Schema.Boolean),
  providerMetadata: Schema.optional(ProviderMetadata),
}).annotate({ identifier: "AI.Event.ToolCall" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ToolCall = String /* Schema.Schema.Type<typeof ToolCall> */; // original: type ToolCall = Schema.Schema.Type<typeof ToolCall>
pub const ToolResult_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("tool-result"),
  id: ToolCallID,
  name: Schema.String,
  namespace: Schema.optional(Schema.String),
  result: ToolResultValue,
  output: Schema.optional(ToolOutput),
  providerExecuted: Schema.optional(Schema.Boolean),
  providerMetadata: Schema.optional(ProviderMetadata),
}).annotate({ identifier: "AI.Event.ToolResult" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ToolResult = String /* Schema.Schema.Type<typeof ToolResult> */; // original: type ToolResult = Schema.Schema.Type<typeof ToolResult>
pub const FinishDetails_SOURCE: &str = r#"Schema.Struct({
  reason: FinishReason,
  /** The provider's human-readable explanation, such as why a content filter stopped the response. */
  detail: Schema.optional(Schema.String),
  raw: Schema.optional(Schema.String),
}).annotate({ identifier: "AI.FinishDetails" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type FinishDetails = String /* Schema.Schema.Type<typeof FinishDetails> */; // original: type FinishDetails = Schema.Schema.Type<typeof FinishDetails>
pub const StepFinish_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("step-finish"),
  index: Schema.Number,
  ...FinishDetails.fields,
  usage: Schema.optional(Usage),
  providerMetadata: Schema.optional(ProviderMetadata),
}).annotate({ identifier: "AI.Event.StepFinish" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type StepFinish = String /* Schema.Schema.Type<typeof StepFinish> */; // original: type StepFinish = Schema.Schema.Type<typeof StepFinish>
pub const Finish_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("finish"),
  ...FinishDetails.fields,
  usage: Schema.optional(Usage),
  /** The final assistant message, set by `ai.stream` and `ai.loop`. */
  message: Schema.optional(AssistantMessage),
  providerMetadata: Schema.optional(ProviderMetadata),
}).annotate({ identifier: "AI.Event.Finish" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Finish = String /* Schema.Schema.Type<typeof Finish> */; // original: type Finish = Schema.Schema.Type<typeof Finish>
pub const MediaEvent_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("media"),
  media: Media.AssetSchema,
  providerMetadata: Schema.optional(ProviderMetadata),
}).annotate({ identifier: "AI.Event.Media" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type MediaEvent = String /* Schema.Schema.Type<typeof MediaEvent> */; // original: type MediaEvent = Schema.Schema.Type<typeof MediaEvent>
pub const RawEvent_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("raw"),
  data: Schema.Unknown,
}).annotate({ identifier: "AI.Event.Raw" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type RawEvent = String /* Schema.Schema.Type<typeof RawEvent> */; // original: type RawEvent = Schema.Schema.Type<typeof RawEvent>
pub const StreamEvent_SOURCE: &str = r#"Object.assign(streamEventTagged, {
  compaction: CompactionPart.make,
  stepStart: StepStart.make,
  textStart: (input: WithID<TextStart, ContentBlockID>) => TextStart.make({ ...input, id: contentBlockID(input.id) }),
  textDelta: (input: WithID<TextDelta, ContentBlockID>) => TextDelta.make({ ...input, id: contentBlockID(input.id) }),
  textEnd: (input: WithID<TextEnd, ContentBlockID>) => TextEnd.make({ ...input, id: contentBlockID(input.id) }),
  reasoningStart: (input: WithID<ReasoningStart, ContentBlockID>) =>
    ReasoningStart.make({ ...input, id: contentBlockID(input.id) }),
  reasoningDelta: (input: WithID<ReasoningDelta, ContentBlockID>) =>
    ReasoningDelta.make({ ...input, id: contentBlockID(input.id) }),
  reasoningEnd: (input: WithID<ReasoningEnd, ContentBlockID>) =>
    ReasoningEnd.make({ ...input, id: contentBlockID(input.id) }),
  toolInputStart: (input: WithID<ToolInputStart, ToolCallID>) =>
    ToolInputStart.make({ ...input, id: toolCallID(input.id) }),
  toolInputDelta: (input: WithID<ToolInputDelta, ToolCallID>) =>
    ToolInputDelta.make({ ...input, id: toolCallID(input.id) }),
  toolInputEnd: (input: WithID<ToolInputEnd, ToolCallID>) => ToolInputEnd.make({ ...input, id: toolCallID(input.id) }),
  toolInputError: (input: WithID<ToolInputError, ToolCallID>) =>
    ToolInputError.make({ ...input, id: toolCallID(input.id) }),
  toolCall: (input: WithID<ToolCall, ToolCallID>) => ToolCall.make({ ...input, id: toolCallID(input.id) }),
  toolResult: (input: Wi ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type StreamEvent = String /* Schema.Schema.Type<typeof streamEventTagged> */; // original: type StreamEvent = Schema.Schema.Type<typeof streamEventTagged>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TextResponse {
    pub message: AssistantMessage,
    pub usage: Option<Usage>,
    pub finish: FinishDetails,
}
#[derive(Debug, Clone, Default)]
pub struct LLMResponse {
}

impl LLMResponse {
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Token usage reported by an LLM provider.
 *
 * **Inclusive totals** (match AI SDK / OpenAI / LangChain convention — a
 * reader from any of those ecosystems sees the number they expect):
 *
 * - `inputTokens` — total prompt tokens, *including* cached reads/writes.
 * - `outputTokens` — total output tokens, *including* reasoning.
 * - `totalTokens` — provider-supplied total, or `inputTokens + outputTokens`.
 *
 * **Non-overlapping breakdown** (every field is independently meaningful;
 * consumers never have to subtract):
 *
 * - `nonCachedInputTokens` — the "fresh" portion of the prompt.
 * - `cacheReadInputTokens` — input tokens served from cache.
 * - `cacheWriteInputTokens` — input tokens written to cache.
 * - `reasoningTokens` — subset of `outputTokens` spent on hidden reasoning.
 *
 * **Invariant**: `nonCachedInputTokens + cacheReadInputTokens +
 * cacheWriteInputTokens = inputTokens`, and `reasoningTokens ≤ outputTokens`.
 * Each protocol mapper computes whichever side it doesn't get natively,
 * with `Math.max(0, …)` clamping for defense against provider bugs. Because
 * every breakdown field is stored independently, downstream consumers can
 * read whatever they need (cost-by-category, context-pressure, AI-SDK-style
 * inclusive total) without ever subtracting — eliminating the underflow
 * class of bug where a clamped difference would silently store the wrong
 * value.
 *
 * **Semantics by provider**:
 *
 * - OpenAI Chat / Responses / Gemini: provider reports inclusive
 *   `inputTokens` and an inclusive `outputTokens`; mapper subtracts to
 *   derive the breakdown.
 * - Anthropic and Bedrock report the input breakdown natively: Anthropic's
 *   `input_tokens` and Bedrock's `inputTokens` are non-cached only. Their
 *   mappers sum the breakdown to derive the inclusive `inputTokens`.
 *   Anthropic's `outputTokens` includes extended thinking. Newer responses
 *   expose that subset as `output_tokens_details.thinking_tokens`, which maps
 *   to `reasoningTokens`; older responses leave it undefined.
 *
 * `providerMetadata` always carries the provider's raw usage payload —
 * keyed by provider name (`{ openai: ... }`, `{ anthropic: ... }`, etc.)
 * — for fields we don't normalize and for billing-level audit trails.
 * Matches the same escape-hatch field on `StreamEvent`.
 */
) {
  /**
   * Non-reasoning output tokens (including compaction summaries) — `outputTokens` minus `reasoningTokens`, clamped
   * to zero. The one place subtraction happens in this contract; the clamp
   * means a provider reporting `reasoningTokens > outputTokens` produces a
   * harmless zero rather than a negative that crashes downstream schemas.
   */
  static visibleOutputTokens(usage: Usage) {
    return Math.max(0, (usage.outputTokens ?? 0) - (usage.reasoningTokens ?? 0))
  }

  static override make(input: UsageInput) {
    return input instanceof Usage ? input : new Usage(input)
  }
}

/**
 * Usage reported by media routes. Providers bill images, video, speech, and transcription in different units, so
 * each response carries the unit it was actually metered in instead of forcing everything into tokens.
 */
/** Token usage from a provider's counts. A usage object without any count is no usage, so it returns undefined. */
/** A replacement context window, not an assistant message to append to prior history. */
) {}

/** A checkpoint only; retained history and replacement-window construction belong to the caller. */
) {}

 replaces accumulated deltas when present. */
  text: Schema.optional(Schema.String),
  providerMetadata: Schema.optional(ProviderMetadata),
}).annotate({ identifier: "AI.Event.TextEnd" })
 replaces accumulated deltas when present. */
  text: Schema.optional(Schema.String),
  providerMetadata: Schema.optional(ProviderMetadata),
}).annotate({ identifier: "AI.Event.ReasoningEnd" })
/** A local tool call whose final input could not be decoded. */
/** Why a model call stopped: the normalized `reason`, a human-readable `detail`, and the provider's `raw` finish reason. */
/** A generated media asset (image, audio, …) emitted by the model as first-class output rather than a tool result. */
/** One provider frame as received, emitted before the events parsed from it when the request sets `includeRaw`. */
const streamEventTagged = Schema.Union([
  CompactionPart,
  StepStart,
  TextStart,
  TextDelta,
  TextEnd,
  ReasoningStart,
  ReasoningDelta,
  ReasoningEnd,
  ToolInputStart,
  ToolInputDelta,
  ToolInputEnd,
  ToolInputError,
  ToolCall,
  ToolResult,
  MediaEvent,
  StepFinish,
  Finish,
  RawEvent,
]).pipe(Schema.toTaggedUnion("type"))

type WithID<Event extends { readonly id: unknown }, ID> = Omit<Event, "type" | "id"> & { readonly id: ID | string }
type WithUsage<Event extends { readonly usage?: Usage }> = Omit<Event, "type" | "usage"> & {
  readonly usage?: UsageInput
}

const contentBlockID = (value: ContentBlockID | string) => ContentBlockID.make(value)
const toolCallID = (value: ToolCallID | string) => ToolCallID.make(value)

/** Joins deltas per fragment, letting an authoritative end value replace that fragment's accumulated deltas. */
const joinFragments = (
  events: ReadonlyArray<StreamEvent>,
  isDelta: (event: StreamEvent) => event is StreamEvent & { id: string; text: string },
  isEnd: (event: StreamEvent) => event is StreamEvent & { id: string; text?: string },
) => {
  const order: string[] = []
  const parts = new Map<string, string>()
  for (const event of events) {
    if (isDelta(event)) {
      if (!parts.has(event.id)) order.push(event.id)
      parts.set(event.id, (parts.get(event.id) ?? "") + event.text)
    }
    if (isEnd(event) && event.text !== undefined) {
      if (!parts.has(event.id)) order.push(event.id)
      parts.set(event.id, event.text)
    }
  }
  return order.map((id) => parts.get(id)).join("")
}

const responseText = (events: ReadonlyArray<StreamEvent>) =>
  joinFragments(
    events,
    (event) => event.type === "text-delta",
    (event) ="#;
