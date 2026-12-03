//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/meta.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ProviderPackage } from "../provider-package.js"
//   import { OpenAIChat } from "../protocols/openai-chat.js"
//   import { AnthropicMessages } from "../protocols/anthropic-messages.js"
//   import { MetaResponses } from "../protocols/meta-responses.js"
//   import { MetaMessages } from "../protocols/meta-messages.js"
//   import { MetaImages } from "../protocols/meta-images.js"
//   import type { ProviderAuthOption } from "../route/auth-options.js"
//   import { Route } from "../route/client.js"
//   import { Endpoint } from "../route/endpoint.js"
//   import { MediaRoute } from "../route/media.js"
//   import { ProviderID, ToolDefinition, type ModelID, type OpenString, type RequestOptions } from "../schema/index.js"
//   import type { OpenResponsesProviderOptionsInput } from "./open-responses-options.js"
//   import { bearerRouteDefaults, toConfig } from "./settings.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const id_SOURCE: &str = r#"ProviderID.make("meta")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ProviderOptionsInput = String /* OpenResponsesProviderOptionsInput &
  Pick<AnthropicMessages.OptionsInput, "thinking" | "effort"> */; // original: type ProviderOptionsInput = OpenResponsesProviderOptionsInput &
  Pick<AnthropicMessages.OptionsInput, "thinking" | "effort">
pub type MessagesOptionsInput = String /* Pick<
  AnthropicMessages.OptionsInput,
  "thinking" | "effort" | "outputConfig" | "output_config" | "serviceTier" | "service_tier" | "metadata"
> & { readonly [key: string]: unknown } */; // original: type MessagesOptionsInput = Pick<
  AnthropicMessages.OptionsInput,
  "thinking" | "effort" | "outputConfig" | "output_config" | "serviceTier" | "service_tier" | "metadata"
> & { readonly [key: string]: unknown }
pub type ImageOptions = String /* MetaImages.ImageOptions */; // original: type ImageOptions = MetaImages.ImageOptions
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WebSearchOptions {
    pub searchContextSize: Option<String /* "low" | "medium" | "high" | (string & {}) */>,
    pub userLocation: Option<String /* { */>,
    pub city: Option<String>,
    pub region: Option<String>,
    pub country: Option<String>,
    pub timezone: Option<String>,
}
pub const webSearch_SOURCE: &str = r#"(options: WebSearchOptions = {}) =>
  ToolDefinition.make({
    name: "web_search",
    description: "Search the web with Meta's hosted search tool.",
    inputSchema: { type: "object", properties: {}, additionalProperties: false },
    native: {
      meta: {
        type: "web_search",
        search_context_size: options.searchContextSize,
        user_location:
          options.userLocation === undefined ? undefined : { type: "approximate", ...options.userLocation },
      },
    },
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImageGenerationOptions {
    pub size: Option<String>,
    pub outputFormat: Option<String /* OpenString<"webp" | "png" | "jpeg"> */>,
    pub reasoningStrength: Option<String /* OpenString<"low" | "high"> */>,
    pub enableImageSearch: Option<bool>,
    pub enableWebSearch: Option<bool>,
    pub enableShell: Option<bool>,
}
pub const imageGeneration_SOURCE: &str = r#"(options: ImageGenerationOptions = {}) =>
  ToolDefinition.make({
    name: "image_generation",
    description: "Generate or edit an image with Muse Image.",
    inputSchema: { type: "object", properties: {}, additionalProperties: false },
    native: {
      meta: {
        type: "image_generation",
        size: options.size,
        output_format: options.outputFormat,
        reasoning_strength: options.reasoningStrength,
        enable_image_search: options.enableImageSearch,
        enable_web_search: options.enableWebSearch,
        enable_shell: options.enableShell,
      },
    },
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Config = String /* Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
    readonly providerOptions?: ProviderOptionsInput
  } */; // original: type Config = Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
    readonly providerOptions?: ProviderOptionsInput
  }
pub type Settings = String /* ProviderPackage.Settings &
  ProviderOptionsInput & {
    readonly apiKey?: string | false
    readonly baseURL?: string
  } */; // original: type Settings = ProviderPackage.Settings &
  ProviderOptionsInput & {
    readonly apiKey?: string | false
    readonly baseURL?: string
  }
pub const routes_SOURCE: &str = r#"[responsesRoute, chatRoute, messagesRoute]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const configure_SOURCE: &str = r#"(input: Config = {}) => {
  const options = bearerRouteDefaults(input, "META_API_KEY", baseURL)
  const configuredResponses = responsesRoute.with(options)
  const configuredChat = chatRoute.with(options)
  const configuredMessages = messagesRoute.with(options)
  const responses = (modelID: string | ModelID) =>
    configuredResponses.model<OpenResponsesProviderOptionsInput>({ id: modelID })
  const chat = (modelID: string | ModelID) =>
    configuredChat.model<OpenResponsesProviderOptionsInput>({
      id: modelID,
      compatibility: { maxTokensField: "max_completion_tokens" },
      capabilities: { cache: { affinity: true } },
    })
  const messages = (modelID: string | ModelID) =>
    configuredMessages.model<MessagesOptionsInput>({
      id: modelID,
    })
  const media = MediaRoute.deployment(input, options.auth)
  const image = (modelID: string | ModelID) => MetaImages.model({ ...media, id: modelID })
  return { id, model: responses, responses, chat, messages, image, configure }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const provider_SOURCE: &str = r#"configure()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const responses_SOURCE: &str = r#"provider.responses"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const chat_SOURCE: &str = r#"provider.chat"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const messages_SOURCE: &str = r#"provider.messages"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const image_SOURCE: &str = r#"provider.image"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const model_SOURCE: &str = r#"(modelID, settings) =>
  configure(toConfig(settings)).responses(modelID)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const chatModel_SOURCE: &str = r#"(modelID, settings) =>
  configure(toConfig(settings)).chat(modelID)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const messagesModel_SOURCE: &str = r#"(modelID, settings) =>
  configure(toConfig(settings)).messages(modelID)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const imageModel_SOURCE: &str = r#"(modelID: string, settings?: Settings) => configure(toConfig(settings)).image(modelID)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const baseURL = "https://api.meta.ai/v1"





const responsesRoute = Route.make({
  id: "meta-responses",
  provider: id,
  providerMetadataKey: "meta",
  protocol: MetaResponses.protocol,
  endpoint: Endpoint.path("/responses", { baseURL }),
  // Meta Responses does not support WebSocket upgrades; always use HTTP/SSE.
  transport: MetaResponses.httpTransport,
  options: { providerOptions: { store: false, include: ["reasoning.encrypted_content"] } },
})

const chatRoute = Route.make({
  id: "meta-chat",
  provider: id,
  providerMetadataKey: "meta",
  protocol: OpenAIChat.protocol,
  endpoint: Endpoint.path("/chat/completions", { baseURL }),
  framing: OpenAIChat.framing,
})

const messagesRoute = Route.make({
  id: "meta-messages",
  provider: id,
  providerMetadataKey: "meta",
  protocol: MetaMessages.protocol,
  endpoint: Endpoint.path("/messages", { baseURL }),
  framing: AnthropicMessages.framing,
  options: { providerOptions: { thinking: { type: "adaptive", display: "omitted" } } },
})"#;
