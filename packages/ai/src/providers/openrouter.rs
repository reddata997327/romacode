//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/openrouter.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import { Route } from "../route/client.js"
//   import { Endpoint } from "../route/endpoint.js"
//   import { Protocol } from "../route/protocol.js"
//   import type { ProviderAuthOption } from "../route/auth-options.js"
//   import {
//   import type { ProviderPackage } from "../provider-package.js"
//   import { SystemOne } from "../protocols/system-one.js"
//   import { OpenAIEmbeddings } from "../protocols/openai-embeddings.js"
//   import { OpenAIImages, type OpenAIImageSizing } from "../protocols/openai-images.js"
//   import { OpenRouterVideo } from "../protocols/openrouter-video.js"
//   import { MediaRoute } from "../route/media.js"
//   import { HttpTransport } from "../route/transport/index.js"
//   import { OpenAIChat } from "../protocols/openai-chat.js"
//   import { OpenResponses } from "../protocols/open-responses.js"
//   import { cacheControl } from "../protocols/utils/cache.js"
//   import { isRecord, JsonObject, lenient, ProviderShared } from "../protocols/shared.js"
//   import type { OpenResponsesProviderOptionsInput } from "./open-responses-options.js"
//   import { bearerRouteDefaults, toConfig } from "./settings.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const id_SOURCE: &str = r#"ProviderID.make("openrouter")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OpenRouterProviderRouting {
    pub order: Option<String /* ReadonlyArray<string> */>,
    pub allow_fallbacks: Option<bool>,
    pub require_parameters: Option<bool>,
    pub data_collection: Option<String /* OpenString<"allow" | "deny"> */>,
    pub only: Option<String /* ReadonlyArray<string> */>,
    pub ignore: Option<String /* ReadonlyArray<string> */>,
    pub quantizations: Option<String /* ReadonlyArray<string> */>,
    pub sort: Option<String /* OpenString<"price" | "throughput" | "latency"> */>,
    pub max_price: Option<String /* Readonly<{ */>,
    pub prompt: Option<String /* number | string */>,
    pub completion: Option<String /* number | string */>,
    pub image: Option<String /* number | string */>,
    pub audio: Option<String /* number | string */>,
    pub request: Option<String /* number | string */>,
    pub zdr: Option<bool>,
}
pub type OpenRouterPlugin = String /* | Readonly<{
      id: "web"
      max_results?: number
      search_prompt?: string
      engine?: OpenString<"native" | "exa">
    }>
  | Readonly<{ id: "file-parser" */; // original: type OpenRouterPlugin = | Readonly<{
      id: "web"
      max_results?: number
      search_prompt?: string
      engine?: OpenString<"native" | "exa">
    }>
  | Readonly<{ id: "file-parser"
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OpenRouterOptions {
    pub debug: Option<String /* Readonly<{ echo_upstream_body?: boolean }> */>,
    pub models: Option<String /* ReadonlyArray<string> */>,
    pub plugins: Option<String /* ReadonlyArray<OpenRouterPlugin> */>,
    pub provider: Option<OpenRouterProviderRouting>,
    pub reasoning: Option<String /* Readonly<{ */>,
    pub enabled: Option<bool>,
    pub exclude: Option<bool>,
    pub effort: Option<String /* OpenString<"none" | "minimal" | "low" | "medium" | "high" | "xhigh" | "max"> */>,
    pub max_tokens: Option<f64>,
    pub usage: Option<String /* boolean | Readonly<{ include: boolean }> */>,
    pub user: Option<String>,
    pub web_search_options: Option<String /* Readonly<{ */>,
    pub max_results: Option<f64>,
    pub search_prompt: Option<String>,
    pub engine: Option<String /* OpenString<"native" | "exa"> */>,
}
pub type OpenRouterProviderOptionsInput = OpenRouterOptions; // original: type OpenRouterProviderOptionsInput = OpenRouterOptions
pub type OpenRouterResponsesProviderOptionsInput = String /* OpenResponsesProviderOptionsInput &
  Pick<OpenRouterOptions, "debug" | "models" | "plugins" | "provider" | "user"> */; // original: type OpenRouterResponsesProviderOptionsInput = OpenResponsesProviderOptionsInput &
  Pick<OpenRouterOptions, "debug" | "models" | "plugins" | "provider" | "user">
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OpenRouterDecisionOptions {
    pub provider: Option<OpenRouterProviderRouting>,
    pub session_id: Option<String>,
    pub trace: Option<String /* Readonly<Record<string, unknown>> */>,
    pub user: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OpenRouterEmbeddingOptions {
    pub provider: Option<OpenRouterProviderRouting>,
    pub user: Option<String>,
}
pub type Config = String /* Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
    readonly providerOptions?: OpenRouterProviderOptionsInput | OpenRouterResponsesProviderOptionsInput
  } */; // original: type Config = Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
    readonly providerOptions?: OpenRouterProviderOptionsInput | OpenRouterResponsesProviderOptionsInput
  }
pub type Settings = String /* OpenRouterProviderOptionsInput> = ProviderPackage.Settings &
  Options & {
    readonly apiKey?: string | false
    readonly baseURL?: string
  } */; // original: type Settings = OpenRouterProviderOptionsInput> = ProviderPackage.Settings &
  Options & {
    readonly apiKey?: string | false
    readonly baseURL?: string
  }
pub type OpenRouterBody = String /* Schema.Schema.Type<typeof OpenRouterBody> */; // original: type OpenRouterBody = Schema.Schema.Type<typeof OpenRouterBody>
pub const protocol_SOURCE: &str = r#"Protocol.make({
  id: "openrouter-chat",
  body: {
    schema: OpenRouterBody,
    from: (request) =>
      OpenAIChat.fromRequest(request, {
        cacheControl: cacheControl(),
        assistant: (source, message) => {
          if (message.role !== "assistant") return message
          const reasoning = source.content
            .filter((part) => part.type === "reasoning")
            .map((part) => part.text)
            .join("")
          const reasoningDetails = Array.isArray(message.reasoning_details) ? message.reasoning_details : undefined
          return {
            ...message,
            reasoning_content: undefined,
            reasoning_text: undefined,
            reasoning: reasoning && reasoningDetails && reasoningDetails.length > 0 ? reasoning : undefined,
            reasoning_details: reasoningDetails,
          }
        },
      }).pipe(Effect.map((body) => bodyOptions(body, request.providerOptions, request.maxTokens))),
  },
  stream: OpenAIChat.protocol.stream,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const route_SOURCE: &str = r#"Route.make({
  id: ADAPTER,
  provider: id,
  providerMetadataKey: "openrouter",
  protocol,
  endpoint: Endpoint.path("/chat/completions", { baseURL }),
  framing: OpenAIChat.framing,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const routes_SOURCE: &str = r#"[route, responsesRoute]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const configure_SOURCE: &str = r#"(input: Config = {}) => {
  const options = bearerRouteDefaults(input, "OPENROUTER_API_KEY", baseURL)
  const chatRoute = route.with(options)
  const configuredResponses = responsesRoute.with(options)
  const decisionRoute = SystemOne.route.with({
    provider: id,
    providerMetadataKey: "openrouter",
    endpoint: options.endpoint,
    auth: options.auth,
    ...mergeTransport(input),
  })
  const media = MediaRoute.deployment({ ...input, baseURL: options.endpoint.baseURL }, options.auth)
  const image = (modelID: string | ModelID, providerOptions?: ProviderOptions) =>
    OpenAIImages.model({
      ...media,
      id: modelID,
      provider: id,
      providerOptions,
      sizing: imageSizing,
      imageInput: "references",
    })
  const video = (modelID: string | ModelID, providerOptions?: ProviderOptions) =>
    OpenRouterVideo.model({ ...media, id: modelID, providerOptions })
  const decision = (modelID: string | ModelID, providerOptions?: ProviderOptions) =>
    decisionRoute.model<OpenRouterDecisionOptions>({
      id: modelID,
      compatibility: { mediaInput: "state" },
      providerOptions,
    })
  const embeddingRoute = OpenAIEmbeddings.route.with({
    provider: id,
    endpoint: options.endpoint,
    auth: options.auth,
    ...mergeTransport(input),
  })
  const embedding = (modelID: string | ModelID, providerOptions?: ProviderOptions) =>
    embeddingRoute.model<OpenRouterEmbeddingOptions>({ id: modelID, providerOptions })
  const chat = (modelID: strin ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const provider_SOURCE: &str = r#"configure()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const decision_SOURCE: &str = r#"provider.decision"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const embedding_SOURCE: &str = r#"provider.embedding"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const image_SOURCE: &str = r#"provider.image"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const video_SOURCE: &str = r#"provider.video"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const chat_SOURCE: &str = r#"provider.chat"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const responses_SOURCE: &str = r#"provider.responses"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const model_SOURCE: &str = r#"(modelID, settings) =>
  configure(toConfig(settings)).model(modelID)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const responsesModel_SOURCE: &str = r#"(modelID, settings) => configure(toConfig(settings)).responses(modelID)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const imageModel_SOURCE: &str = r#"(modelID: string, settings?: Settings) => {
  const input = toConfig(settings)
  return configure(input).image(modelID, input.providerOptions)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const videoModel_SOURCE: &str = r#"(modelID: string, settings?: Settings) => {
  const input = toConfig(settings)
  return configure(input).video(modelID, input.providerOptions)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const decisionModel_SOURCE: &str = r#"(modelID: string, settings?: Settings) => {
  const input = toConfig(settings)
  return configure(input).decision(modelID, input.providerOptions)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const embeddingModel_SOURCE: &str = r#"(modelID: string, settings?: Settings) => {
  const input = toConfig(settings)
  return configure(input).embedding(modelID, input.providerOptions)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { OpenRouterVideoOptions } from "../protocols/openrouter-video.js"

const baseURL = "https://openrouter.ai/api/v1"
const ADAPTER = "openrouter"



 max_files?: number; pdf?: { engine?: string } }>
  | Readonly<{ id: "moderation" }>
  | Readonly<{ id: "response-healing" }>
  | Readonly<{ id: "auto-router"; allowed_models?: ReadonlyArray<string> }>
  | Readonly<{ id: string & {}; [key: string]: unknown }>







const SharedOptions = Schema.Struct({
  models: lenient(Schema.Array(Schema.String)),
  provider: lenient(JsonObject),
  plugins: lenient(Schema.Array(JsonObject)),
  debug: lenient(JsonObject),
  user: lenient(Schema.String),
})

const Options = Schema.Struct({
  ...SharedOptions.fields,
  usage: lenient(Schema.Union([Schema.Boolean, JsonObject])),
  web_search_options: lenient(JsonObject),
  reasoning: lenient(JsonObject),
})
const decodeOptions = Schema.decodeUnknownSync(Options)

const OpenRouterBody = Schema.StructWithRest(
  Schema.Struct({
    ...OpenAIChat.bodyFields,
    ...Options.fields,
    usage: Schema.optional(JsonObject),
  }),
  [JsonObject],
)
// OpenRouter forwards `reasoning.max_tokens` as the upstream thinking budget. Upstreams such as Anthropic and Alibaba
// reject one that is not below the output limit; 1,024 is Anthropic's minimum budget.
const fitReasoning = (reasoning: Record<string, unknown>, maxTokens: number | undefined) =>
  typeof reasoning.max_tokens === "number"
    ? { ...reasoning, max_tokens: ProviderShared.fitThinkingBudget(reasoning.max_tokens, maxTokens, 1_024) }
    : reasoning

const bodyOptions = (body: OpenAIChat.OpenAIChatBody, input: unknown, maxTokens: number | undefined) => {
  const openrouter = isRecord(input) ? input : {}
  const options = Object.fromEntries(
    Object.entries(openrouter).filter(([key]) => !(key in Options.fields) && key !== "promptCacheKey"),
  )
  const known = decodeOptions(openrouter)
  const usage =
    openrouter.usage === undefined || known.usage === true
      ? { include: true }
      : known.usage === false
        ? { include: false }
        : known.usage
  return {
    ...options,
    ...body,
    ...(usage !== undefined ? { usage } : {}),
    ...sharedOptions(known),
    ...(known.web_search_options !== undefined ? { web_search_options: known.web_search_options } : {}),
    ...(known.reasoning !== undefined ? { reasoning: fitReasoning(known.reasoning, maxTokens) } : {}),
  }
}

const IMAGE_RESOLUTIONS = new Set(["512", "768", "1K", "1.5K", "2K", "4K"])

// A pixel `size` renders at the upstream's own tier (Gemini 2K comes back as 4K) and FLUX 3 rejects it, so sizing goes
// out as an aspect ratio and a resolution tier. Values OpenRouter doesn't list are left out.
const imageSizing: OpenAIImageSizing = (request) => {
  const resolution = request.resolution
    ?.toUpperCase()
    .replace(/^0\.5K$/, "512")
    .replace(/^0\.75K$/, "768")
  return {
    aspect_ratio: request.aspect,
    resolution: resolution !== undefined && IMAGE_RESOLUTIONS.has(resolution) ? resolution : undefined,
  }
}

const sharedOptions = (known: typeof SharedOptions.Type) => ({
  ...(known.models !== undefined ? { models: known.models } : {}),
  ...(known.provider !== undefined ? { provider: known.provider } : {}),
  ...(known.plugins !== undefined ? { plugins: known.plugins } : {}),
  ...(known.debug !== undefined ? { debug: known.debug } : {}),
  ...(known.user !== undefined ? { user: known.user } : {}),
})

const OpenRouterResponsesBody = Schema.Struct({
  ...OpenResponses.OpenResponsesBody.fields,
  ...SharedOptions.fields,
})
type OpenRouterResponsesBody = Schema.Schema.Type<typeof OpenRouterResponsesBody>

const responsesProtocol = Protocol.make({
  id: "openrouter-responses",
  body: {
    schema: OpenRouterResponsesBody,
    from: (request) =>
      OpenResponses.fromRequest(request).pipe(
        Effect.map((body) => ({ ...body, ...sharedOptions(decodeOptions(request.providerOptions ?? {})) })),
      ),
  },
  stream: OpenResponses.protocol.stream,
  supportsEffortUpdates: OpenResponses.protocol.supportsEffortUpdates,
})

const responsesRoute = Route.make({
  id: "openrouter-responses",
  provider: id,
  providerMetadataKey: "openrouter",
  protocol: responsesProtocol,
  endpoint: Endpoint.path("/responses", { baseURL }),
  transport: HttpTransport.sseJson.with<OpenRouterResponsesBody>(),
  options: { providerOptions: { store: false, include: ["reasoning.encrypted_content"] } },
})"#;
