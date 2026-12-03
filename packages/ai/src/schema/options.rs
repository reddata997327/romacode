//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/schema/options.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { ModelID, ProviderID } from "./ids.js"
//   import type { AnyRoute, CompactionOperations } from "../route/client.js"
//   import { isRecord } from "../utils/record.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const JsonSchema_SOURCE: &str = r#"Schema.Record(Schema.String, Schema.Unknown)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type JsonSchema = String /* Schema.Schema.Type<typeof JsonSchema> */; // original: type JsonSchema = Schema.Schema.Type<typeof JsonSchema>
pub const mergeJsonRecords_SOURCE: &str = r#"(
  ...items: ReadonlyArray<Record<string, unknown> | undefined>
): Record<string, unknown> | undefined => {
  const defined = items.filter((item): item is Record<string, unknown> => item !== undefined)
  if (defined.length === 0) return undefined
  if (defined.length === 1 && Object.values(defined[0]).every((value) => value !== undefined)) return defined[0]
  const result: Record<string, unknown> = {}
  for (const item of defined) {
    for (const [key, value] of Object.entries(item)) {
      if (value === undefined) continue
      result[key] = isRecord(result[key]) && isRecord(value) ? mergeJsonRecords(result[key], value) : value
    }
  }
  return Object.keys(result).length === 0 ? undefined : result
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ProviderOptions_SOURCE: &str = r#"Schema.Record(Schema.String, Schema.Unknown)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ProviderOptions = String /* Schema.Schema.Type<typeof ProviderOptions> */; // original: type ProviderOptions = Schema.Schema.Type<typeof ProviderOptions>
pub const ProviderMetadata_SOURCE: &str = r#"Schema.Record(Schema.String, Schema.Record(Schema.String, Schema.Unknown)).annotate({
  identifier: "AI.ProviderMetadata",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ProviderMetadata = String /* Schema.Schema.Type<typeof ProviderMetadata> */; // original: type ProviderMetadata = Schema.Schema.Type<typeof ProviderMetadata>
pub const mergeProviderOptions_SOURCE: &str = r#"(
  ...items: ReadonlyArray<ProviderOptions | undefined>
): ProviderOptions | undefined => mergeJsonRecords(...items)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const HttpTimeout_SOURCE: &str = r#"Schema.Union([Schema.Number.check(Schema.isGreaterThan(0)), Schema.Literal(false)])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type HttpTimeout = String /* Schema.Schema.Type<typeof HttpTimeout> */; // original: type HttpTimeout = Schema.Schema.Type<typeof HttpTimeout>
pub const DEFAULT_HTTP_TIMEOUT_MS_SOURCE: &str = r#"300_000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const DEFAULT_CHUNK_TIMEOUT_MS_SOURCE: &str = r#"900_000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const RequestEncoding_SOURCE: &str = r#"Schema.Literals(["zstd", "gzip", "none"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type RequestEncoding = String /* Schema.Schema.Type<typeof RequestEncoding> */; // original: type RequestEncoding = Schema.Schema.Type<typeof RequestEncoding>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClientTls {
    pub cert: String,
    pub key: String,
    pub passphrase: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TimeoutConfig {
    pub total: Option<HttpTimeout>,
    pub headers: Option<HttpTimeout>,
    pub chunk: Option<HttpTimeout>,
}
pub type RequestTimeout = String /* HttpTimeout | TimeoutConfig */; // original: type RequestTimeout = HttpTimeout | TimeoutConfig
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HttpOptions {
    pub headers: Option<String /* Record<string, string> */>,
    pub timeout: Option<RequestTimeout>,
    pub query: Option<String /* Record<string, string> */>,
    pub body: Option<String /* Record<string, unknown> */>,
    pub encoding: Option<RequestEncoding>,
    pub tls: Option<ClientTls>,
    pub fetch: Option<String /* typeof globalThis.fetch */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RequestHttpOptions {
    pub fetch: Option<String /* typeof globalThis.fetch */>,
    pub http: Option<HttpOptions>,
    pub model: Model,
    pub providerOptions: Option<Options>,
    pub headers: String /* mergeStringRecords(...http.map((item) => item?.headers)), */,
    pub timeout: String /* someDefined({ */,
    pub total: String /* last(timeouts.map((item) => item.total)), */,
    pub chunk: String /* last(timeouts.map((item) => item.chunk)), */,
    pub query: String /* mergeStringRecords(...http.map((item) => item?.query)), */,
    pub body: String /* mergeJsonRecords(...http.map((item) => item?.body)), */,
    pub encoding: String /* last(http.map((item) => item?.encoding)), */,
    pub tls: String /* last(http.map((item) => item?.tls)), */,
    pub maxTokens: String /* Schema.optionalKey(Schema.Number), */,
    pub temperature: String /* Schema.optionalKey(Schema.Number), */,
    pub topP: String /* Schema.optionalKey(Schema.Number), */,
    pub topK: String /* Schema.optionalKey(Schema.Number), */,
    pub frequencyPenalty: String /* Schema.optionalKey(Schema.Number), */,
    pub presencePenalty: String /* Schema.optionalKey(Schema.Number), */,
    pub seed: String /* Schema.optionalKey(Schema.Number), */,
    pub stop: String /* Schema.optionalKey(Schema.Array(Schema.String)), */,
    pub sanitizer: String /* Schema.optional(LanguageModelSanitizerCompatibility), */,
    pub reasoningField: String /* Schema.optional(Schema.String), */,
    pub requireReasoning: String /* Schema.optional(Schema.Boolean), */,
    pub maxTokensField: String /* Schema.optional(LanguageModelMaxTokensFieldCompatibility), */,
    pub requireFinishReason: String /* Schema.optional(Schema.Boolean), */,
    pub requireAssistantAfterTool: String /* Schema.optional(Schema.Boolean), */,
    pub cacheFormat: String /* Schema.optional(LanguageModelCacheFormatCompatibility), */,
    pub zaiToolStream: String /* Schema.optional(Schema.Boolean), */,
    pub requireSignature: String /* Schema.optional(Schema.Boolean), */,
    pub supportsThinkingBlockBinding: String /* Schema.optional(Schema.Boolean), */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TransportOptions {
    pub http: Option<HttpOptions>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BaseRequest {
    pub model: Model,
    pub providerOptions: Option<Options>,
    pub http: Option<RequestHttpOptions>,
}
pub const timeoutConfig_SOURCE: &str = r#"(timeout: RequestTimeout | undefined): TimeoutConfig =>
  typeof timeout === "object" ? timeout : { total: timeout }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const mergeTransport_SOURCE: &str = r#"(...items: ReadonlyArray<TransportOptions | undefined>): TransportOptions => {
  const http = items.map((item) => item?.http)
  const timeouts = http.map((item) => timeoutConfig(item?.timeout))
  return {
    http: someDefined({
      headers: mergeStringRecords(...http.map((item) => item?.headers)),
      timeout: someDefined({
        total: last(timeouts.map((item) => item.total)),
        headers: last(timeouts.map((item) => item.headers)),
        chunk: last(timeouts.map((item) => item.chunk)),
      }),
      query: mergeStringRecords(...http.map((item) => item?.query)),
      body: mergeJsonRecords(...http.map((item) => item?.body)),
      encoding: last(http.map((item) => item?.encoding)),
      tls: last(http.map((item) => item?.tls)),
    }),
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const GenerationOptions_SOURCE: &str = r#"Schema.Struct({
  maxTokens: Schema.optionalKey(Schema.Number),
  temperature: Schema.optionalKey(Schema.Number),
  topP: Schema.optionalKey(Schema.Number),
  topK: Schema.optionalKey(Schema.Number),
  frequencyPenalty: Schema.optionalKey(Schema.Number),
  presencePenalty: Schema.optionalKey(Schema.Number),
  seed: Schema.optionalKey(Schema.Number),
  stop: Schema.optionalKey(Schema.Array(Schema.String)),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type GenerationOptionsFields = String; // original interface had only unsupported members
pub const mergeGeneration_SOURCE: &str = r#"(...items: ReadonlyArray<GenerationOptionsFields | undefined>) =>
  Object.fromEntries(
    Object.keys(GenerationOptions.fields).map((key) => [
      key,
      last(items.map((item) => item?.[key as keyof GenerationOptionsFields])),
    ]),
  ) as GenerationOptionsFields"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RequestOptions {
    pub providerOptions: Option<ProviderOptions>,
}
pub const mergeRequestOptions_SOURCE: &str = r#"(
  ...items: ReadonlyArray<RequestOptions | undefined>
): RequestOptions | undefined => {
  const merged = Object.entries({
    ...mergeTransport(...items),
    ...mergeGeneration(...items),
    providerOptions: mergeProviderOptions(...items.map((item) => item?.providerOptions)),
  }).filter(([, value]) => value !== undefined)
  return merged.length === 0 ? undefined : (Object.fromEntries(merged) as RequestOptions)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type OpenString = String /* Known | (string & {}) */; // original: type OpenString = Known | (string & {})
pub const ReasoningEfforts: Vec<&str> = vec!["none", "minimal", "low", "medium", "high", "xhigh", "max"];
pub type ReasoningEffort = String /* OpenString<(typeof ReasoningEfforts)[number]> */; // original: type ReasoningEffort = OpenString<(typeof ReasoningEfforts)[number]>
pub const ReasoningEffort_SOURCE: &str = r#"Schema.declare<ReasoningEffort>(
  (value): value is ReasoningEffort => typeof value === "string",
  { title: "ReasoningEffort" },
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const LanguageModelSanitizerCompatibility_SOURCE: &str = r#"Schema.Literals(["gemini", "moonshot", "none"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type LanguageModelSanitizerCompatibility = String /* Schema.Schema.Type<typeof LanguageModelSanitizerCompatibility> */; // original: type LanguageModelSanitizerCompatibility = Schema.Schema.Type<typeof LanguageModelSanitizerCompatibility>
pub const LanguageModelMaxTokensFieldCompatibility_SOURCE: &str = r#"Schema.Literals(["max_completion_tokens", "max_tokens"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type LanguageModelMaxTokensFieldCompatibility = String /* Schema.Schema.Type<
  typeof LanguageModelMaxTokensFieldCompatibility
> */; // original: type LanguageModelMaxTokensFieldCompatibility = Schema.Schema.Type<
  typeof LanguageModelMaxTokensFieldCompatibility
>
pub const LanguageModelCacheFormatCompatibility_SOURCE: &str = r#"Schema.Literals(["anthropic", "alibaba"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type LanguageModelCacheFormatCompatibility = String /* Schema.Schema.Type<typeof LanguageModelCacheFormatCompatibility> */; // original: type LanguageModelCacheFormatCompatibility = Schema.Schema.Type<typeof LanguageModelCacheFormatCompatibility>
#[derive(Debug, Clone, Default)]
pub struct LanguageModelCompatibility {
}

impl LanguageModelCompatibility {
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Capabilities {
    pub tools: Option<String /* { */>,
    pub supported: Option<bool>,
    pub strict: Option<bool>,
    pub choice: Option<String /* ReadonlyArray<"auto" | "none" | "required" | "tool"> */>,
    pub search: Option<bool>,
}
#[derive(Debug, Clone, Default)]
pub struct LanguageModel {
}

impl LanguageModel {
    pub fn new(_input: String /* LanguageModel.ConstructorInput<Compact> */) -> Self {
        Default::default()
    }

}
pub type LanguageModelInput = String /* LanguageModel.Input */; // original: type LanguageModelInput = LanguageModel.Input
pub type LanguageModelProviderOptions = String /* SelectedModel extends LanguageModel<infer Options> ? Options : never */; // original: type LanguageModelProviderOptions = SelectedModel extends LanguageModel<infer Options> ? Options : never
pub const LanguageModelSchema_SOURCE: &str = r#"Schema.declare((value): value is LanguageModel => value instanceof LanguageModel, {
  expected: "AI.LanguageModel",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const CacheTTL_SOURCE: &str = r#"Schema.TemplateLiteral([Schema.Number, Schema.Literals(["ms", "s", "m", "h", "d"])]).check(
  Schema.isPattern(/^\d+(ms|s|m|h|d)$/),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CacheTTL = String /* typeof CacheTTL.Type */; // original: type CacheTTL = typeof CacheTTL.Type
#[derive(Debug, Clone, Default)]
pub struct CacheHint {
}

impl CacheHint {
}
pub const CachePolicyObject_SOURCE: &str = r#"Schema.Struct({
  tools: Schema.optional(Schema.Boolean),
  system: Schema.optional(Schema.Boolean),
  messages: Schema.optional(
    Schema.Union([
      Schema.Literal("latest-user-message"),
      Schema.Literal("latest-assistant"),
      Schema.Struct({ tail: Schema.Natural }),
    ]),
  ),
  ttl: Schema.optional(CacheTTL),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CachePolicyObject = String /* Schema.Schema.Type<typeof CachePolicyObject> */; // original: type CachePolicyObject = Schema.Schema.Type<typeof CachePolicyObject>
pub const CachePolicy_SOURCE: &str = r#"Schema.Union([Schema.Literal("auto"), Schema.Literal("none"), CachePolicyObject])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CachePolicy = String /* Schema.Schema.Type<typeof CachePolicy> */; // original: type CachePolicy = Schema.Schema.Type<typeof CachePolicy>

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const mergeStringRecords = (
  ...items: ReadonlyArray<Record<string, string> | undefined>
): Record<string, string> | undefined => {
  const defined = items.filter((item): item is Record<string, string> => item !== undefined)
  if (defined.length === 0) return undefined
  if (defined.length === 1) return defined[0]
  const result = Object.fromEntries(
    defined.flatMap((item) =>
      Object.entries(item).filter((entry): entry is [string, string] => entry[1] !== undefined),
    ),
  )
  return Object.keys(result).length === 0 ? undefined : result
}

/** Milliseconds for an HTTP timeout, or `false` to disable it. */
/** Applied to `timeout.headers` when a request leaves it unset. */
/**
 * Applied to `timeout.chunk` when a request leaves it unset. Some providers, such as DeepSeek, have specifically asked
 * clients to allow at least 15 minutes, because their models can stream nothing for minutes while they reason.
 */
/** `Content-Encoding` for JSON request bodies; `none` sends plain JSON. */
/** PEM client certificate and private key, with the passphrase of an encrypted key. */


/** Per-phase time limits in milliseconds. */


/** Milliseconds for the whole request, `false` to disable it, or per-phase limits. */
/** HTTP settings shared by requests, models and routes. */
 and omitting it keeps the provider default.
) {}

// Auto-placement policy for prompt caching. The protocol-neutral lowering step
// reads this and injects `CacheHint`s at the configured boundaries; the
// per-protocol body builders then translate those hints into wire markers as
// usual. `"auto"` is the default for agent loops — it places
// breakpoints at the last tool definition, the first and last distinct system
// parts, and the conversation tail so recent prefixes remain reusable during
// tool loops.
//
// Pass `"none"` to opt out entirely (the legacy behavior). Pass the granular
// object form to choose placements exactly; an object with only `ttl` keeps
// the automatic placements and sets their lifetime. Routes without inline
// markers send `ttl` as a request-level cache option where one exists."#;
