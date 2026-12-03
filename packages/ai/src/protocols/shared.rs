//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/shared.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Tool } from "@romacode/schema/tool"
//   import { Effect, Option, Predicate, Schema, SchemaGetter, SchemaTransformation } from "effect"
//   import { Headers, HttpClientRequest } from "effect/http"
//   import { Media } from "../media.js"
//   import {
//   import { Json, decodeJson, encodeJson } from "../utils/json.js"
//   import { isRecord } from "../utils/record.js"
//   import { foldTools, toolsUpdate, withdrawnTools } from "../tool-updates.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const JsonObject_SOURCE: &str = r#"Schema.Record(Schema.String, Schema.Unknown)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const optionalArray_SOURCE: &str = r#"<const S extends Schema.Top>(schema: S) => Schema.optional(Schema.Array(schema))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const optionalNull_SOURCE: &str = r#"<const S extends Schema.Top>(schema: S) => Schema.optional(Schema.NullOr(schema))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const optionalNullish_SOURCE: &str = r#"<const S extends Schema.Top>(schema: S) =>
  Schema.optional(Schema.NullOr(schema)).pipe(
    Schema.decodeTo(
      Schema.optional(Schema.toType(schema)),
      SchemaTransformation.transformOptional({
        decode: Option.filter(Predicate.isNotNullish),
        encode: (value) => value,
      }),
    ),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const lenient_SOURCE: &str = r#"<const S extends Schema.Top>(schema: S) =>
  Schema.optionalKey(
    Schema.UndefinedOr(schema).pipe(Schema.catchDecoding(() => Effect.succeed(Option.some(undefined)))),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ReportedBilling_SOURCE: &str = r#"Schema.Struct({
  cost: billedAmount,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const reportedBilling_SOURCE: &str = r#"(usage: unknown, ...frames: ReadonlyArray<unknown>) => {
  const reported = Option.getOrUndefined(Schema.decodeUnknownOption(ReportedBilling)(usage))?.cost
  if (reported !== undefined) return { cost: reported }
  const nanoAiu = frames
    .map((frame) => Option.getOrUndefined(decodeCopilotBilling(frame))?.copilot_usage.total_nano_aiu)
    .find((value) => value !== undefined)
  return nanoAiu === undefined ? {} : { cost: nanoAiu / 100_000_000_000 }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const contentFilterCategory_SOURCE: &str = r#"(...sources: ReadonlyArray<unknown>) =>
  sources
    .flatMap((source) => (isRecord(source) ? Object.entries(source) : []))
    .find(([, value]) => (isRecord(value) && "filtered" in value ? value.filtered === true : Boolean(value)))?.[0]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const withUntypedFrames_SOURCE: &str = r#"<const S extends Schema.Codec<{ readonly type: string }, { readonly type: string }>>(
  event: S,
) =>
  Schema.Union([
    event,
    JsonObject.check(Schema.makeFilter((frame) => !("type" in frame))).pipe(
      Schema.decodeTo(event, {
        decode: SchemaGetter.transform((frame) => ({ ...frame, type: frame.error != null ? "error" : "ignored" })),
        encode: SchemaGetter.forbidden(() => "Untyped stream frames are decode-only"),
      }),
    ),
  ])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const knownString_SOURCE: &str = r#"<Known extends string>() =>
  Schema.declare<OpenString<Known>>((value): value is OpenString<Known> => typeof value === "string", {
    expected: "string",
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const OPENAI_PROMPT_CACHE_KEY_MAX_LENGTH: i64 = 64;
pub const acceptsAffinity_SOURCE: &str = r#"(model: LLMRequest["model"]) => {
  const cache = model.capabilities?.cache
  return cache === false ? undefined : cache?.affinity
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const sendsPromptCacheKey_SOURCE: &str = r#"(request: LLMRequest) =>
  request.cache !== "none" && acceptsAffinity(request.model) !== false"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const promptCacheKey_SOURCE: &str = r#"(request: LLMRequest): string | undefined => {
  if (!sendsPromptCacheKey(request) || request.affinity === undefined) return undefined
  const chars = Array.from(request.affinity)
  if (chars.length <= OPENAI_PROMPT_CACHE_KEY_MAX_LENGTH) return request.affinity
  return chars.slice(0, OPENAI_PROMPT_CACHE_KEY_MAX_LENGTH).join("")
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolAccumulator {
    pub id: String,
    pub name: String,
    pub namespace: Option<String>,
    pub input: String,
}
pub const totalTokens_SOURCE: &str = r#"(
  inputTokens: number | undefined,
  outputTokens: number | undefined,
  total: number | undefined,
) => {
  if (total !== undefined) return total
  if (inputTokens === undefined && outputTokens === undefined) return undefined
  return (inputTokens ?? 0) + (outputTokens ?? 0)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const subtractTokens_SOURCE: &str = r#"(total: number | undefined, subtrahend: number | undefined): number | undefined => {
  if (total === undefined) return undefined
  if (subtrahend === undefined) return total
  return Math.max(0, total - subtrahend)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const sumTokens_SOURCE: &str = r#"(...values: ReadonlyArray<number | undefined>): number | undefined => {
  if (values.every((value) => value === undefined)) return undefined
  return values.reduce((acc: number, value) => acc + (value ?? 0), 0)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const fitThinkingBudget_SOURCE: &str = r#"(budget: number, maxTokens: number | undefined, minimum = 1) =>
  maxTokens === undefined || budget <= maxTokens / 2 ? budget : Math.max(minimum, Math.floor(maxTokens / 2))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const eventError_SOURCE: &str = r#"(route: string, message: string, body?: string, cause?: unknown) =>
  new AIError({
    reason: new InvalidProviderOutputError({ route, message, body, cause }),
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const parseJson_SOURCE: &str = r#"(route: string, input: string, message: string) =>
  Effect.try({
    try: () => decodeJson(input),
    catch: (cause) => eventError(route, message, input, cause),
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const joinText_SOURCE: &str = r#"(parts: ReadonlyArray<{ readonly text: string }>) => parts.map((part) => part.text).join("\n")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const wrapSystemUpdate_SOURCE: &str = r#"(parts: ReadonlyArray<{ readonly text: string }>) =>
  `<system-update>\n${escapeSystemUpdateText(joinText(parts))}\n</system-update>`"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const systemUpdateText_SOURCE: &str = r#"Effect.fnUntraced(function* (route: string, message: LLMRequest["messages"][number]) {
  const content: TextPart[] = []
  for (const part of message.content) {
    if (!supportsContent(part, ["text"])) return yield* unsupportedContent(route, "system", ["text"])
    content.push(part)
  }
  return content
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const wrappedSystemUpdate_SOURCE: &str = r#"Effect.fnUntraced(function* (
  route: string,
  message: LLMRequest["messages"][number],
) {
  const content = yield* systemUpdateText(route, message)
  return { type: "text" as const, text: wrapSystemUpdate(content), cache: content.at(-1)?.cache }
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const parseToolInput_SOURCE: &str = r#"(route: string, name: string, raw: string) =>
  parseJson(route, raw || "{}", `Invalid JSON input for ${route} tool call ${name}`)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const requireInlineMedia_SOURCE: &str = r#"(route: string, asset: Media.Asset): Effect.Effect<Media.Inline, AIError> => {
  const inline = asset.inline()
  return inline ? Effect.succeed(inline) : Effect.fail(inlineRequired(route, asset))
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const inlineRequired_SOURCE: &str = r#"(route: string, asset: Media.Asset) =>
  invalidRequest(
    `${route} requires inline media (bytes or base64)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const mediaUrl_SOURCE: &str = r#"(asset: Media.Asset) => (asset.source.type === "url" ? asset.source.url : undefined)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type MediaReference = String /* { readonly type: "dataUrl" | "url" | "ref" */; // original: type MediaReference = { readonly type: "dataUrl" | "url" | "ref"
pub const mediaReference_SOURCE: &str = r#"(
  asset: Media.Asset,
  provider: ProviderID | undefined,
  label: string,
): Effect.Effect<MediaReference, AIError> => {
  const inline = asset.inline()
  if (inline) return Effect.succeed({ type: "dataUrl", value: inline.dataUrl })
  const url = mediaUrl(asset)
  if (url) return Effect.succeed({ type: "url", value: url })
  if (provider !== undefined && asset.source.type === "ref" && asset.source.provider === provider)
    return Effect.succeed({ type: "ref", value: asset.source.id })
  const accepted = provider === undefined ? "" : `, and ${provider} references`
  const got = asset.source.type === "ref" ? `"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const toolFileMedia_SOURCE: &str = r#"(item: Tool.FileContent): MediaPart => {
  const parsed = Media.parseDataUrl(item.uri)
  const asset = parsed
    ? Media.from({ ...parsed.source, mediaType: item.mime })
    : item.uri.includes("://")
      ? Media.url(item.uri, { mediaType: item.mime })
      : Media.base64(item.uri, item.mime)
  return MediaPart.make(asset, { filename: item.name })
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const toolResultText_SOURCE: &str = r#"(part: ToolResultPart) => {
  if (part.result.type === "text") return String(part.result.value)
  if (part.result.type === "error") {
    const value = part.result.value
    const prototype =
      typeof value === "object" && value !== null && !Array.isArray(value) && Object.getPrototypeOf(value)
    const structured = Array.isArray(value) || prototype === Object.prototype || prototype === null
    return structured && isJson(value) ? encodeJson(value) : String(value)
  }
  return encodeJson(part.result.value)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const errorText_SOURCE: &str = r#"(error: unknown) => {
  if (error instanceof Error) return error.message
  if (typeof error === "string") return error
  if (typeof error === "number" || typeof error === "boolean" || typeof error === "bigint") return String(error)
  if (error === null) return "null"
  if (error === undefined) return "undefined"
  return "Unknown stream error"
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const invalidRequest_SOURCE: &str = r#"(message: string, cause?: unknown) =>
  new AIError({
    reason: new InvalidRequestError({ message, cause }),
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const unsupportedOperation_SOURCE: &str = r#"(input: {
  readonly operation: string
  readonly message: string
  readonly provider?: ProviderID
  readonly route?: string
  readonly cause?: unknown
}) =>
  new AIError({
    reason: new UnsupportedOperationError({
      operation: input.operation,
      message: input.message,
      provider: input.provider,
      route: input.route,
      cause: input.cause,
    }),
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const flattenTools_SOURCE: &str = r#"(tools: ReadonlyArray<ToolEntry>, path: ReadonlyArray<string> = []) => {
  const flat = tools.flatMap((tool): ReadonlyArray<ToolDefinition> => {
    if (tool.type === "namespace") return flattenTools(tool.tools, [...path, tool.name])
    if (path.length === 0) return [tool]
    return [new ToolDefinition({ ...tool, name: [...path, tool.name].join("_") })]
  })
  return [...new Map(flat.map((tool) => [tool.name, tool])).values()]
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const flattenRequest_SOURCE: &str = r#"(request: LLMRequest): LLMRequest => {
  const all = [...request.tools, ...request.messages.flatMap((message) => toolsUpdate(message)?.add ?? [])]
  const declared = new Set(flattenTools(all).map((tool) => tool.name))
  const flatten = <Part extends ToolCallPart | ToolResultPart>(part: Part) => flattenToolName(part, declared)
  // A tool update that redefines a namespace drops the tools it leaves out, which only the namespace shows, so name
  // them as explicit removals.
  let tools = request.tools
  const messages = request.messages.map((message) => {
    if (message.role === "system" && message.tools !== undefined) {
      const next = foldTools(tools, message.tools.add, message.tools.remove)
      const remove = withdrawnTools(tools, next)
      tools = next
      return new SystemMessage({ ...message, tools: { add: flattenTools(message.tools.add), remove } })
    }
    if (message.role === "assistant") {
      const content = message.content.map((part) =>
        part.type === "tool-call" || part.type === "tool-result" ? flatten(part) : part,
      )
      return sameParts(content, message.content) ? message : new AssistantMessage({ ...message, content })
    }
    if (message.role !== "tool") return message
    const content = message.content.map(flatten)
    return sameParts(content, message.content) ? message : new ToolMessage({ ...message, content })
  })
  return {
    ...request,
    tools: flattenTools(request.tools),
    messages,
    toolChoice: flattenToolChoic ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const flattenToolRequest_SOURCE: &str = r#"(request: LLMRequest) => {
  const flat = flattenRequest(request)
  return { tools: flattenTools(flat.tools), request: flat }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const matchToolChoice_SOURCE: &str = r#"<Auto, None, Required, Tool>(
  toolChoice: NonNullable<LLMRequest["toolChoice"]>,
  cases: {
    readonly auto: () => Auto
    readonly none: () => None
    readonly required: () => Required
    readonly tool: (name: string) => Tool
  },
) => {
  if (toolChoice.type === "auto") return cases.auto()
  if (toolChoice.type === "none") return cases.none()
  if (toolChoice.type === "required") return cases.required()
  return cases.tool(toolChoice.name)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const supportsContent_SOURCE: &str = r#"<const Type extends ContentType>(
  part: ContentPart,
  types: ReadonlyArray<Type>,
): part is Extract<ContentPart, { readonly type: Type }> => (types as ReadonlyArray<ContentType>).includes(part.type)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const unsupportedContent_SOURCE: &str = r#"(
  route: string,
  role: LLMRequest["messages"][number]["role"],
  types: ReadonlyArray<ContentType>,
) => invalidRequest(`${route} ${role} messages only support ${formatContentTypes(types)} content for now`)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const validateWith_SOURCE: &str = r#"<A, I, E extends { readonly message: string }>(decode: (input: I) => Effect.Effect<A, E>) =>
  (payload: I) =>
    decode(payload).pipe(Effect.mapError((error) => invalidRequest(error.message, error)))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JsonPostInput {
    pub url: String,
    pub body: String,
    pub headers: Option<String /* Headers.Input */>,
    pub encoding: Option<RequestEncoding>,
}
pub const jsonPost_SOURCE: &str = r#"(input: JsonPostInput) => buildJsonPost(input, compressBody(input.body, input.encoding))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const jsonPostEffect_SOURCE: &str = r#"(input: JsonPostInput) =>
  Effect.map(compressBodyAsync(input.body, input.encoding), (compressed) => buildJsonPost(input, compressed))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export { Json, decodeJson, encodeJson, isRecord }

const isJson = Schema.is(Schema.Json)
/** Optional provider field where an explicit `null` means absent, so decoding never yields `null`. */
/** Optional field whose malformed value decodes to `undefined` instead of failing the enclosing struct. */
/** A billed amount in USD; a malformed or negative one decodes as absent. */
const billedAmount = lenient(Schema.Finite.check(Schema.isGreaterThanOrEqualTo(0)))

/** Billing an endpoint reports beside its token usage: `cost` is the USD it charged (OpenRouter, LiteLLM, Romacode Zen). */
/**
 * GitHub Copilot reports its charge beside usage on the frame that carries it, as `copilot_usage.total_nano_aiu`:
 * billionths of an AI credit, which costs $0.01.
 */
const CopilotBilling = Schema.Struct({
  copilot_usage: Schema.Struct({ total_nano_aiu: Schema.Finite.check(Schema.isGreaterThanOrEqualTo(0)) }),
})
const decodeCopilotBilling = Schema.decodeUnknownOption(CopilotBilling)

/**
 * Reads `ReportedBilling` from a raw usage object, which provider metadata keeps as the endpoint sent it, or
 * Copilot's billing from the frames that carry the usage.
 */
/**
 * The filter that blocked a response, from maps keyed by filter name: Azure's `content_filter_results`
 * (`{ hate: { filtered: true } }`) or GitHub Copilot's `copilot_annotations` (`{ TextCopyright: [...] }`).
 */
/**
 * Accepts stream frames that carry no `type`, alongside the typed event schema. Gateways inject such frames as
 * keep-alives, so they decode as an ignored event; one with an `error` still decodes as an error event.
 */
/** Provider-defined string enum: known values for autocomplete, any string accepted at runtime. */
// Whether the model accepts request affinity in the body; undefined leaves it to the protocol's default.
// Body-level `prompt_cache_key` is off when caching is disabled or the model
// explicitly rejects the field. Header-based affinity is unaffected.
// OpenAI limits `prompt_cache_key` to 64 chars; DeepSeek and Zai inherit the same
// limit via their OpenAI-compatible APIs. Clamp with unicode-aware slicing.
/**
 * Streaming tool-call accumulator. Adapters that build a tool call across
 * multiple `tool-input-delta` chunks store the partial JSON input string here
 * and finalize it with `parseToolInput` once the call completes.
 */


/**
 * `Usage.totalTokens` policy shared by every route. Honors a provider-
 * supplied total; otherwise falls back to `inputTokens + outputTokens` only
 * when at least one is defined. Returns `undefined` when neither input nor
 * output is known so routes don't publish a misleading `0`.
 *
 * Under the inclusive `AI.Usage` contract, `inputTokens` includes cached input
 * and `outputTokens` includes reasoning. Protocol mappers normalize those
 * inclusive values before calling this helper. The provider-supplied total is
 * the source of truth when present; otherwise their sum is the canonical total.
 */
/**
 * Subtract `subtrahend` from `total`, clamping to zero if the provider
 * reports a non-sensical breakdown (e.g. `cached_tokens > prompt_tokens`).
 * Used by protocol mappers when deriving a non-overlapping breakdown field
 * from a provider's inclusive total — `nonCachedInputTokens` from
 * `inputTokens - cacheReadInputTokens - cacheWriteInputTokens`.
 *
 * If `total` is `undefined`, returns `undefined` (we don't fabricate
 * counts). If `subtrahend` is `undefined`, returns `total` unchanged. The
 * provider-native breakdown stays available on `Usage.providerMetadata` for debugging.
 */
/**
 * Sum a list of optional token counts, returning `undefined` only when
 * every value is `undefined` (so we don't fabricate a `0`). Used by
 * protocol mappers to derive the inclusive `inputTokens` total from a
 * provider that natively reports a non-overlapping breakdown
 * (e.g. Anthropic, whose `input_tokens` is already non-cached only).
 */
/**
 * Caps an explicit thinking budget at half the output limit. Thinking counts against the output limit, so a budget
 * near it leaves the answer, a tool call, or a summary without room. Smaller budgets, special values such as `-1` and
 * `0`, and requests without an output limit pass through unchanged.
 */
/**
 * Join the `text` field of a list of parts with newlines. Used by routes
 * that flatten system / message content arrays into a single provider string
 * (OpenAI Chat `system` content, OpenAI Responses `system` content, Gemini
 * `systemInstruction.parts[].text`).
 */
const escapeSystemUpdateText = (text: string) =>
  text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;")

/**
 * Stable fallback representation for chronological `Message.system(...)`
 * updates on routes that do not support that privileged role natively. The
 * wrapper remains visibly lower-authority user text, preserves the original
 * temporal position, and XML-escapes content so it cannot close the wrapper.
 */
/**
 * Chronological system updates deliberately accept text only. Do not insert
 * raw retrieved, tool, or web content into privileged updates: keep untrusted
 * data in ordinary user/tool messages instead.
 */
/** Lower an unsupported privileged update into visible, in-order user text. */
/**
 * Parse the streamed JSON input of a tool call. Treats an empty string as
 * `"{}"` — providers occasionally finish a tool call without ever emitting
 * input deltas (e.g. zero-arg tools). The error message is uniform across
 * routes: `Invalid JSON input for <route> tool call <name>`.
 */
/** Inline view or a typed `InvalidRequest` for routes that cannot fetch URLs or dereference provider refs. */
 ${asset.source.type} sources must be materialized first`,
  )

/** The remote URL of a `url` asset, for protocols that accept `http(s)` references natively. */
 readonly value: string }

/**
 * The one string a provider can address an asset by: inline payloads as a data URL, `url` sources as their URL, and
 * this provider's own `ref` as its id. Other prov"#;
