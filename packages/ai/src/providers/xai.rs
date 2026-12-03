//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/xai.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { AuthOptions, type ProviderAuthOption } from "../route/auth-options.js"
//   import { Route } from "../route/client.js"
//   import { Endpoint } from "../route/endpoint.js"
//   import { MediaRoute } from "../route/media.js"
//   import { ProviderID, type ModelID, type ProviderOptions, type RequestOptions } from "../schema/index.js"
//   import { OpenAIChat } from "../protocols/openai-chat.js"
//   import { OpenResponsesChannel } from "../protocols/open-responses-channel.js"
//   import { XAIResponses } from "../protocols/xai-responses.js"
//   import { XAIImages } from "../protocols/xai-images.js"
//   import { XAIVideo } from "../protocols/xai-video.js"
//   import type { OpenAIOptionsInput } from "./openai-options.js"
//   import type { ProviderPackage } from "../provider-package.js"
//   import { toConfig } from "./settings.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const id_SOURCE: &str = r#"ProviderID.make("xai")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type XAIProviderOptionsInput = String /* OpenAIOptionsInput &
  XAIResponses.OptionsInput & { readonly contextManagement?: never } */; // original: type XAIProviderOptionsInput = OpenAIOptionsInput &
  XAIResponses.OptionsInput & { readonly contextManagement?: never }
pub type Config = String /* Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
    readonly providerOptions?: XAIProviderOptionsInput
  } */; // original: type Config = Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
    readonly providerOptions?: XAIProviderOptionsInput
  }
pub type Settings = String /* ProviderPackage.Settings &
  XAIProviderOptionsInput & {
    readonly apiKey?: string | false
    readonly baseURL?: string
  } */; // original: type Settings = ProviderPackage.Settings &
  XAIProviderOptionsInput & {
    readonly apiKey?: string | false
    readonly baseURL?: string
  }
pub const routes_SOURCE: &str = r#"[responsesRoute, chatRoute]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const configure_SOURCE: &str = r#"(input: Config = {}) => {
  const responsesRoute = configuredResponsesRoute(input)
  const chatRoute = configuredChatRoute(input)
  const responses = (modelID: string | ModelID) => responsesRoute.model<XAIProviderOptionsInput>({ id: modelID })
  const chat = (modelID: string | ModelID) => chatRoute.model<XAIProviderOptionsInput>({ id: modelID })
  const media = MediaRoute.deployment(input, auth(input))
  return {
    id,
    model: responses,
    responses,
    chat,
    image: (modelID: string | ModelID, providerOptions?: ProviderOptions) =>
      XAIImages.model({ ...media, id: modelID, providerOptions }),
    video: (modelID: string | ModelID, providerOptions?: ProviderOptions) =>
      XAIVideo.model({ ...media, id: modelID, providerOptions }),
    configure,
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const provider_SOURCE: &str = r#"configure()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const model_SOURCE: &str = r#"(
  modelID,
  settings,
) => configure(toConfig(settings)).model(modelID)"#;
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
pub const responses_SOURCE: &str = r#"provider.responses"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const chat_SOURCE: &str = r#"provider.chat"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const image_SOURCE: &str = r#"provider.image"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const video_SOURCE: &str = r#"provider.video"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const baseURL = "https://api.x.ai/v1"

export type { XAIImageOptions } from "../protocols/xai-images.js"
export type { XAIVideoOptions } from "../protocols/xai-video.js"

const RESPONSES_WEBSOCKET_ROTATE_AFTER_MS = 24 * 60 * 1000

const responsesRoute = Route.make({
  compact: { endpoint: XAIResponses.compact },
  id: "xai-responses",
  provider: id,
  providerMetadataKey: "xai",
  protocol: XAIResponses.protocol,
  endpoint: Endpoint.path("/responses", { baseURL }),
  transport: OpenResponsesChannel.transport({
    id: "xai-responses",
    name: "xAI Responses",
    rotateAfterMs: RESPONSES_WEBSOCKET_ROTATE_AFTER_MS,
    // xAI continues a chain only from stored responses: with `store: false` (the route default) `previous_response_id`
    // fails with "Response with id=… not found", so those steps are sent in full over the reused connection. It also
    // rejects `instructions` next to `previous_response_id` and keeps the instructions of the response it continues.
    continuation: ({ instructions: _instructions, ...request }) => (request.store === false ? undefined : request),
  }),
  options: { providerOptions: { store: false, include: ["reasoning.encrypted_content"] } },
})

const chatRoute = Route.make({
  id: "xai-chat",
  provider: id,
  providerMetadataKey: "xai",
  protocol: OpenAIChat.protocol,
  endpoint: Endpoint.path("/chat/completions", { baseURL }),
  framing: OpenAIChat.framing,
  headers: ({ request }): Record<string, string> => (request.affinity ? { "x-grok-conv-id": request.affinity } : {}),
})

const auth = (options: ProviderAuthOption<"optional">) => AuthOptions.bearer(options, "XAI_API_KEY")

const configuredResponsesRoute = (input: Config) => {
  const { apiKey: _, auth: _auth, baseURL: endpoint, ...rest } = input
  return responsesRoute.with({
    ...rest,
    endpoint: { baseURL: endpoint ?? baseURL },
    auth: auth(input),
  })
}

const configuredChatRoute = (input: Config) => {
  const { apiKey: _, auth: _auth, baseURL: endpoint, ...rest } = input
  return chatRoute.with({
    ...rest,
    endpoint: { baseURL: endpoint ?? baseURL },
    auth: auth(input),
  })
}"#;
