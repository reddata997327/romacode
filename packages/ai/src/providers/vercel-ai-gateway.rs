//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/vercel-ai-gateway.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import { AnthropicMessages } from "../protocols/anthropic-messages.js"
//   import { OpenAIChat } from "../protocols/openai-chat.js"
//   import { OpenResponses } from "../protocols/open-responses.js"
//   import { OpenAIDecisions } from "../protocols/openai-decisions.js"
//   import { OpenAIEmbeddings } from "../protocols/openai-embeddings.js"
//   import { OpenAIImages, type OpenAIImageSizing } from "../protocols/openai-images.js"
//   import { XAIImages } from "../protocols/xai-images.js"
//   import { ProviderShared } from "../protocols/shared.js"
//   import { gatewayProtocol } from "../protocols/utils/gateway-protocol.js"
//   import type { ProviderPackage } from "../provider-package.js"
//   import type { ProviderAuthOption } from "../route/auth-options.js"
//   import { Route } from "../route/client.js"
//   import { Endpoint } from "../route/endpoint.js"
//   import { Framing } from "../route/framing.js"
//   import { MediaRoute } from "../route/media.js"
//   import type { Protocol } from "../route/protocol.js"
//   import {
//   import type { OpenResponsesProviderOptionsInput } from "./open-responses-options.js"
//   import { bearerRouteDefaults, toConfig } from "./settings.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const id_SOURCE: &str = r#"ProviderID.make("vercel-ai-gateway")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GatewayOptions {
    pub caching: Option<String /* "auto" | (string & {}) */>,
    pub only: Option<String /* ReadonlyArray<string> */>,
    pub order: Option<String /* ReadonlyArray<string> */>,
    pub sort: Option<String /* "cost" | "tps" | "ttft" | (string & {}) */>,
    pub models: Option<String /* ReadonlyArray<string | Readonly<Record<string, unknown>>> */>,
    pub zeroDataRetention: Option<bool>,
    pub disallowPromptTraining: Option<bool>,
    pub has: Option<String /* ReadonlyArray< */>,
    pub quotaEntityId: Option<String>,
    pub serviceTier: Option<String /* "flex" | "priority" | (string & {}) */>,
    pub user: Option<String>,
    pub tags: Option<String /* ReadonlyArray<string> */>,
    pub byok: Option<String /* Readonly<Record<string, ReadonlyArray<Readonly<Record<string, unknown>>>>> */>,
    pub inferenceRegion: Option<String>,
    pub providerTimeouts: Option<String /* { */>,
}
pub type ProviderOptionsInput = String /* OpenResponsesProviderOptionsInput &
  Omit<AnthropicMessages.OptionsInput, "thinking"> & {
    /** Reasoning configuration for Messages (`thinking`) or Chat (`reasoning.enabled` + `reasoning.max_tokens`). 
    readonly thinking?:
      | AnthropicMessages.OptionsInput["thinking"]
      | {
          readonly type: "enabled" | "adaptive" | "disabled" | (string & {})
          readonly budgetTokens?: number
          readonly budget_tokens?: number
        }
    /** Gateway routing, fallback, BYOK, compliance, and attribution options sent under `body.providerOptions.gateway`. 
    readonly gateway?: GatewayOptions
    /** Provider-specific options forwarded under their upstream namespace in `body.providerOptions` (e.g. `{ anthropic: { ... } }`). 
    readonly upstream?: Readonly<Record<string, Readonly<Record<string, unknown>>>>
    /** Responses API automatic-cache lifetime (`"5m"` or `"1h"`), sent as top-level `cache_ttl`. 
    readonly cacheTTL?: "5m" | "1h" | (string & {})
    /** Responses API count of stable input items to anchor for caching, sent as top-level `cache_anchor_items`. 
    readonly cacheAnchorItems?: number
  } */; // original: type ProviderOptionsInput = OpenResponsesProviderOptionsInput &
  Omit<AnthropicMessages.OptionsInput, "thinking"> & {
    /** Reasoning configuration for Messages (`thinking`) or Chat (`reasoning.enabled` + `reasoning.max_tokens`). 
    readonly thinking?:
      | AnthropicMessages.OptionsInput["thinking"]
      | {
          readonly type: "enabled" | "adaptive" | "disabled" | (string & {})
          readonly budgetTokens?: number
          readonly budget_tokens?: number
        }
    /** Gateway routing, fallback, BYOK, compliance, and attribution options sent under `body.providerOptions.gateway`. 
    readonly gateway?: GatewayOptions
    /** Provider-specific options forwarded under their upstream namespace in `body.providerOptions` (e.g. `{ anthropic: { ... } }`). 
    readonly upstream?: Readonly<Record<string, Readonly<Record<string, unknown>>>>
    /** Responses API automatic-cache lifetime (`"5m"` or `"1h"`), sent as top-level `cache_ttl`. 
    readonly cacheTTL?: "5m" | "1h" | (string & {})
    /** Responses API count of stable input items to anchor for caching, sent as top-level `cache_anchor_items`. 
    readonly cacheAnchorItems?: number
  }
pub type Config = String /* Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
    readonly providerOptions?: ProviderOptionsInput
  } */; // original: type Config = Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
    readonly providerOptions?: ProviderOptionsInput
  }
pub type Settings = String /* ProviderPackage.Settings & ProviderOptionsInput & { readonly apiKey?: string | false } */; // original: type Settings = ProviderPackage.Settings & ProviderOptionsInput & { readonly apiKey?: string | false }
pub const routes_SOURCE: &str = r#"[messagesRoute, responsesRoute, chatRoute]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const configure_SOURCE: &str = r#"(input: Config = {}) => {
  const configured = bearerRouteDefaults(input, ["AI_GATEWAY_API_KEY", "VERCEL_OIDC_TOKEN"], baseURL)
  const messages = (modelID: string | ModelID) =>
    messagesRoute.with(configured).model<ProviderOptionsInput>({
      id: modelID,
      // Recorded Gateway translations for non-Claude models return thinking with empty signatures.
      compatibility: { requireSignature: modelID.startsWith("anthropic/") },
    })
  const responses = (modelID: string | ModelID) =>
    responsesRoute.with(configured).model<ProviderOptionsInput>({ id: modelID })
  const chat = (modelID: string | ModelID) =>
    chatRoute
      .with(configured)
      .model<ProviderOptionsInput>({ id: modelID, compatibility: { reasoningField: "reasoning" } })
  // Each family uses the API whose Gateway translation carries its reasoning state across turns.
  const model = (modelID: string | ModelID) => {
    if (/^(openai\/gpt-|spacexai\/grok-)/.test(modelID)) return responses(modelID)
    if (modelID.startsWith("meta/muse-")) return chat(modelID)
    return messages(modelID)
  }
  const media = MediaRoute.deployment({ ...input, baseURL: configured.endpoint.baseURL }, configured.auth)
  const image = (modelID: string | ModelID, providerOptions?: ProviderOptions) =>
    OpenAIImages.model({ ...media, id: modelID, provider: id, providerOptions, sizing: imageSizing })
  const decisionRoute = OpenAIDecisions.route.with({
    provider: id,
    endpoint: { baseURL: configured.endpoint.baseU ..."#;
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
pub const messages_SOURCE: &str = r#"provider.messages"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const responses_SOURCE: &str = r#"provider.responses"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const chat_SOURCE: &str = r#"provider.chat"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const image_SOURCE: &str = r#"provider.image"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const model_SOURCE: &str = r#"(modelID, settings) =>
  configure(toConfig(settings)).model(modelID)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const messagesModel_SOURCE: &str = r#"(modelID, settings) =>
  configure(toConfig(settings)).messages(modelID)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const responsesModel_SOURCE: &str = r#"(modelID, settings) =>
  configure(toConfig(settings)).responses(modelID)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const chatModel_SOURCE: &str = r#"(modelID, settings) =>
  configure(toConfig(settings)).chat(modelID)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const imageModel_SOURCE: &str = r#"(modelID: string, settings?: Settings) => {
  const input = toConfig(settings)
  return configure(input).image(modelID, input.providerOptions)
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
const _MODULE_REMAINDER: &str = r#"const baseURL = "https://ai-gateway.vercel.sh/v1"



const GatewayOptionsSchema = Schema.Struct({
  gateway: Schema.optional(Schema.Record(Schema.String, Schema.Unknown)),
  upstream: Schema.optional(ProviderMetadata),
  reasoningEffort: Schema.optional(ReasoningEffort),
  thinking: Schema.optional(
    Schema.Struct({
      type: Schema.String,
      budgetTokens: Schema.optional(Schema.Number),
      budget_tokens: Schema.optional(Schema.Number),
    }),
  ),
  cacheTTL: Schema.optional(Schema.String),
  cacheAnchorItems: Schema.optional(Schema.Number),
})
const decodeOptions = ProviderShared.validateWith(Schema.decodeUnknownEffect(GatewayOptionsSchema))

const prepare = (api: "messages" | "responses" | "chat") =>
  Effect.fnUntraced(function* (request: LLMRequest) {
    const options = yield* decodeOptions(request.providerOptions ?? {})
    const providerOptions = (() => {
      if (!options.upstream && !options.gateway) return undefined
      if (!options.gateway) return options.upstream
      return { ...options.upstream, gateway: options.gateway }
    })()
    switch (api) {
      case "messages": {
        const effort = options.reasoningEffort
        if (effort === undefined) return { request, body: { providerOptions } }
        const enabled = effort !== "none"
        const thinking = request.providerOptions?.thinking ?? { type: enabled ? "adaptive" : "disabled" }
        const next = {
          ...request,
          providerOptions: {
            ...request.providerOptions,
            effort: enabled ? effort : undefined,
            thinking,
          },
        }
        return { request: next, body: { providerOptions } }
      }
      case "responses":
        return {
          request,
          body: {
            providerOptions,
            cache_ttl: options.cacheTTL,
            cache_anchor_items: options.cacheAnchorItems,
          },
        }
      case "chat": {
        if (!options.thinking) return { request, body: { providerOptions } }
        const reasoning = {
          enabled: options.thinking.type !== "disabled",
          max_tokens: options.thinking.budgetTokens ?? options.thinking.budget_tokens,
        }
        return { request, body: { providerOptions, reasoning } }
      }
    }
  })

const route = <Body, Event, State>(input: {
  readonly id: string
  readonly protocol: Protocol<Body, string, Event, State>
  readonly api: "messages" | "responses" | "chat"
  readonly path: string
  readonly framing: Framing.Definition<string>
  readonly options?: RequestOptions
}) =>
  Route.make({
    id: input.id,
    provider: id,
    providerMetadataKey: id,
    protocol: gatewayProtocol(input.protocol, { id: input.id, prepare: prepare(input.api) }),
    endpoint: Endpoint.path(input.path, { baseURL }),
    framing: input.framing,
    headers: ({ request }): Record<string, string> =>
      request.affinity ? { "x-session-affinity": request.affinity } : {},
    options: input.options,
  })

const messagesRoute = route({
  id: "vercel-ai-gateway-messages",
  protocol: AnthropicMessages.protocol,
  api: "messages",
  path: "/messages",
  framing: AnthropicMessages.framing,
  options: { http: { headers: { "anthropic-version": "2023-06-01" } } },
})
const responsesRoute = route({
  id: "vercel-ai-gateway-responses",
  protocol: OpenResponses.protocol,
  api: "responses",
  path: "/responses",
  framing: Framing.sse,
  options: { providerOptions: { store: false, include: ["reasoning.encrypted_content"] } },
})
const chatRoute = route({
  id: "vercel-ai-gateway-chat",
  protocol: OpenAIChat.protocol,
  api: "chat",
  path: "/chat/completions",
  framing: OpenAIChat.framing,
})

// The Gateway passes `size` through to most image models, but Grok ignores it and renders 1024x1024; it only reads
// sizing from `providerOptions.xai`.
const imageSizing: OpenAIImageSizing = (request) => {
  if (!/^(spacexai|xai)\//.test(request.model.id)) return OpenAIImages.pixelSize(request)
  if (request.aspect === undefined && request.resolution === undefined) return undefined
  return { providerOptions: { xai: { aspect_ratio: request.aspect, resolution: XAIImages.resolution(request) } } }
}"#;
