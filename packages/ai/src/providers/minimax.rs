//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/minimax.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import type { ProviderPackage } from "../provider-package.js"
//   import { AnthropicMessages } from "../protocols/anthropic-messages.js"
//   import { MiniMaxImages, type MiniMaxImageOptions } from "../protocols/minimax-images.js"
//   import { MiniMaxVideo, type MiniMaxVideoOptions } from "../protocols/minimax-video.js"
//   import { OpenAIChat } from "../protocols/openai-chat.js"
//   import { OpenResponses } from "../protocols/open-responses.js"
//   import { ProviderShared } from "../protocols/shared.js"
//   import type { ProviderAuthOption } from "../route/auth-options.js"
//   import { Route } from "../route/client.js"
//   import { Endpoint } from "../route/endpoint.js"
//   import { Framing } from "../route/framing.js"
//   import { MediaRoute } from "../route/media.js"
//   import { Protocol } from "../route/protocol.js"
//   import {
//   import { bearerRouteDefaults, toConfig } from "./settings.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const id_SOURCE: &str = r#"ProviderID.make("minimax")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type MessagesOptionsInput = String /* {
  /** M3 defaults to disabled */; // original: type MessagesOptionsInput = {
  /** M3 defaults to disabled
pub type ChatOptionsInput = String /* {
  /** M3 defaults to adaptive */; // original: type ChatOptionsInput = {
  /** M3 defaults to adaptive
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ResponsesOptionsInput {
    pub reasoningEffort: Option<String /* "none" | "minimal" | "low" | "medium" | "high" | (string & {}) */>,
}
pub type ProviderOptionsInput = String /* MessagesOptionsInput | ChatOptionsInput | ResponsesOptionsInput */; // original: type ProviderOptionsInput = MessagesOptionsInput | ChatOptionsInput | ResponsesOptionsInput
pub type Config = String /* Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    /** Overrides the selected API's base URL, including its version prefix. 
    readonly baseURL?: string
    readonly providerOptions?: ProviderOptionsInput
  } */; // original: type Config = Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    /** Overrides the selected API's base URL, including its version prefix. 
    readonly baseURL?: string
    readonly providerOptions?: ProviderOptionsInput
  }
pub type Settings = String /* MessagesOptionsInput> = ProviderPackage.Settings &
  Options & {
    readonly apiKey?: string | false
    readonly baseURL?: string
  } */; // original: type Settings = MessagesOptionsInput> = ProviderPackage.Settings &
  Options & {
    readonly apiKey?: string | false
    readonly baseURL?: string
  }
pub const routes_SOURCE: &str = r#"[messagesRoute, chatRoute, responsesRoute]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const configure_SOURCE: &str = r#"(input: Config = {}) => {
  const defaults = bearerRouteDefaults(input, "MINIMAX_API_KEY")
  const messages = (modelID: string | ModelID) =>
    messagesRoute.with(defaults).model<MessagesOptionsInput>({
      id: modelID,
      compatibility: { requireSignature: false },
    })
  const chat = (modelID: string | ModelID) =>
    chatRoute.with(defaults).model<ChatOptionsInput>({
      id: modelID,
      capabilities: { tools: { strict: false } },
    })
  const responses = (modelID: string | ModelID) =>
    responsesRoute.with(defaults).model<ResponsesOptionsInput>({ id: modelID })
  const media = MediaRoute.deployment(input, defaults.auth)
  const image = (modelID: string | ModelID, providerOptions?: ProviderOptions) =>
    MiniMaxImages.model({ ...media, id: modelID, providerOptions })
  // H3 is under /v2 and Hailuo under /v1, so video drops the version a shared `baseURL` carries for the other APIs.
  const videoBaseURL = media.baseURL?.replace(/(\/v1)?\/*$/, "")
  const video = (modelID: string | ModelID, providerOptions?: ProviderOptions) =>
    MiniMaxVideo.model({ ...media, baseURL: videoBaseURL, id: modelID, providerOptions })
  return { id, model: messages, messages, chat, responses, image, video, configure }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const provider_SOURCE: &str = r#"configure()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const model_SOURCE: &str = r#"(modelID, settings) =>
  configure(toConfig(settings)).model(modelID)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const imageModel_SOURCE: &str = r#"(modelID: string, settings?: Settings<MiniMaxImageOptions>) => {
  const input = toConfig<Settings<{}>>(settings)
  return configure(input).image(modelID, input.providerOptions)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const videoModel_SOURCE: &str = r#"(modelID: string, settings?: Settings<MiniMaxVideoOptions>) => {
  const input = toConfig<Settings<{}>>(settings)
  return configure(input).video(modelID, input.providerOptions)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const messages_SOURCE: &str = r#"provider.messages"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const chat_SOURCE: &str = r#"provider.chat"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const responses_SOURCE: &str = r#"provider.responses"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const image_SOURCE: &str = r#"provider.image"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const video_SOURCE: &str = r#"provider.video"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"M2.x always thinks. */
  readonly thinking?: { readonly type: "adaptive" | "disabled" }
  readonly metadata?: AnthropicMessages.OptionsInput["metadata"]
}

 M2.x always thinks. */
  readonly thinking?: { readonly type: "adaptive" | "disabled" | (string & {}) }
  /** Separates reasoning from text. Defaults to true. */
  readonly reasoningSplit?: boolean
}

export type { MiniMaxImageOptions, MiniMaxVideoOptions }

const ChatOptions = Schema.Struct({
  thinking: Schema.optional(Schema.Struct({ type: Schema.String })),
  reasoningSplit: Schema.optional(Schema.Boolean),
})

const chatProtocol = Protocol.make({
  id: "minimax-chat",
  body: {
    schema: Schema.Struct({
      ...OpenAIChat.bodyFields,
      thinking: ChatOptions.fields.thinking,
      reasoning_split: Schema.Boolean,
    }),
    from: Effect.fn("MiniMax.chatFromRequest")(function* (request: LLMRequest) {
      const options = yield* ProviderShared.validateWith(Schema.decodeUnknownEffect(ChatOptions))(
        request.providerOptions ?? {},
      )
      return {
        ...(yield* OpenAIChat.protocol.body.from(request)),
        thinking: options.thinking,
        // MiniMax otherwise embeds <think> tags in ordinary assistant text.
        reasoning_split: options.reasoningSplit ?? true,
      }
    }),
  },
  stream: OpenAIChat.protocol.stream,
})

const messagesRoute = Route.make({
  id: "minimax-messages",
  provider: id,
  providerMetadataKey: "minimax",
  protocol: AnthropicMessages.protocol,
  endpoint: Endpoint.path("/messages", { baseURL: "https://api.minimax.io/anthropic/v1" }),
  framing: AnthropicMessages.framing,
  headers: () => ({ "anthropic-version": "2023-06-01" }),
})

const chatRoute = Route.make({
  id: "minimax-chat",
  provider: id,
  providerMetadataKey: "minimax",
  protocol: chatProtocol,
  endpoint: Endpoint.path("/chat/completions", { baseURL: "https://api.minimax.io/v1" }),
  framing: OpenAIChat.framing,
})

const responsesRoute = Route.make({
  id: "minimax-responses",
  provider: id,
  providerMetadataKey: "minimax",
  protocol: OpenResponses.protocol,
  endpoint: Endpoint.path("/responses", { baseURL: "https://api.minimax.io/v1" }),
  framing: Framing.sse,
})"#;
