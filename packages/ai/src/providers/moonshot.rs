//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/moonshot.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import type { ProviderPackage } from "../provider-package.js"
//   import { AnthropicMessages } from "../protocols/anthropic-messages.js"
//   import { OpenAIChat } from "../protocols/openai-chat.js"
//   import { OpenResponses } from "../protocols/open-responses.js"
//   import { ProviderShared } from "../protocols/shared.js"
//   import type { ProviderAuthOption } from "../route/auth-options.js"
//   import { Route } from "../route/client.js"
//   import { Endpoint } from "../route/endpoint.js"
//   import { Framing } from "../route/framing.js"
//   import { Protocol } from "../route/protocol.js"
//   import { ProviderID, type LLMRequest, type ModelID, type RequestOptions } from "../schema/index.js"
//   import { bearerRouteDefaults, toConfig } from "./settings.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const id_SOURCE: &str = r#"ProviderID.make("moonshotai")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ReasoningEffort = String /* "low" | "high" | "max" | (string & {}) */; // original: type ReasoningEffort = "low" | "high" | "max" | (string & {})
pub type ChatOptionsInput = String /* {
  /** K3 always reasons */; // original: type ChatOptionsInput = {
  /** K3 always reasons
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MessagesOptionsInput {
    pub effort: Option<ReasoningEffort>,
    pub metadata: Option<String /* AnthropicMessages.OptionsInput["metadata"] */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ResponsesOptionsInput {
    pub reasoningEffort: Option<ReasoningEffort>,
    pub safetyIdentifier: Option<String>,
}
pub type Config = String /* Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    /** Overrides the selected API's base URL, including its version prefix. 
    readonly baseURL?: string
    readonly providerOptions?: ChatOptionsInput | MessagesOptionsInput | ResponsesOptionsInput
  } */; // original: type Config = Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    /** Overrides the selected API's base URL, including its version prefix. 
    readonly baseURL?: string
    readonly providerOptions?: ChatOptionsInput | MessagesOptionsInput | ResponsesOptionsInput
  }
pub type Settings = String /* ChatOptionsInput> = ProviderPackage.Settings &
  Options & {
    readonly apiKey?: string | false
    readonly baseURL?: string
  } */; // original: type Settings = ChatOptionsInput> = ProviderPackage.Settings &
  Options & {
    readonly apiKey?: string | false
    readonly baseURL?: string
  }
pub const routes_SOURCE: &str = r#"[chatRoute, messagesRoute, responsesRoute]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const configure_SOURCE: &str = r#"(input: Config = {}) => {
  const defaults = bearerRouteDefaults(input, ["MOONSHOT_API_KEY", "MOONSHOTAI_API_KEY"])
  const chat = (modelID: string | ModelID) =>
    chatRoute.with(defaults).model<ChatOptionsInput>({
      id: modelID,
      compatibility: {
        maxTokensField: "max_tokens",
        sanitizer: "moonshot",
        reasoningField: "reasoning_content",
      },
      capabilities: { tools: { strict: false }, cache: { affinity: true } },
    })
  const messages = (modelID: string | ModelID) =>
    messagesRoute.with(defaults).model<MessagesOptionsInput>({
      id: modelID,
      compatibility: { requireSignature: false, sanitizer: "moonshot" },
    })
  const responses = (modelID: string | ModelID) =>
    responsesRoute
      .with(defaults)
      .model<ResponsesOptionsInput>({ id: modelID, compatibility: { sanitizer: "moonshot" } })
  return { id, model: chat, chat, messages, responses, configure }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const provider_SOURCE: &str = r#"configure()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const chat_SOURCE: &str = r#"provider.chat"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const messages_SOURCE: &str = r#"provider.messages"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const responses_SOURCE: &str = r#"provider.responses"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const model_SOURCE: &str = r#"(modelID, settings) =>
  configure(toConfig(settings)).model(modelID)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"omitted effort uses the model's default. */
  readonly reasoningEffort?: ReasoningEffort
  /** K2.6 supports disabling thinking; K2.7 Code always thinks and preserves reasoning. */
  readonly thinking?: {
    readonly type: "enabled" | "disabled" | (string & {})
    readonly keep?: "all" | (string & {}) | null
  }
}

const ChatOptions = Schema.Struct({
  reasoningEffort: Schema.optional(Schema.String),
  thinking: Schema.optional(
    Schema.Struct({ type: Schema.String, keep: Schema.optional(Schema.NullOr(Schema.String)) }),
  ),
})

const chatProtocol = Protocol.make({
  id: "moonshot-chat",
  body: {
    schema: Schema.Struct({ ...OpenAIChat.bodyFields, thinking: ChatOptions.fields.thinking }),
    from: Effect.fn("Moonshot.chatFromRequest")(function* (request: LLMRequest) {
      const options = yield* ProviderShared.validateWith(Schema.decodeUnknownEffect(ChatOptions))(
        request.providerOptions ?? {},
      )
      return { ...(yield* OpenAIChat.protocol.body.from(request)), thinking: options.thinking }
    }),
  },
  stream: OpenAIChat.protocol.stream,
})

const chatRoute = Route.make({
  id: "moonshot-chat",
  provider: id,
  providerMetadataKey: "moonshot",
  protocol: chatProtocol,
  endpoint: Endpoint.path("/chat/completions", { baseURL: "https://api.moonshot.ai/v1" }),
  framing: OpenAIChat.framing,
})

const messagesRoute = Route.make({
  id: "moonshot-messages",
  provider: id,
  providerMetadataKey: "moonshot",
  protocol: AnthropicMessages.protocol,
  endpoint: Endpoint.path("/messages", { baseURL: "https://api.moonshot.ai/anthropic/v1" }),
  framing: AnthropicMessages.framing,
})

const responsesRoute = Route.make({
  id: "moonshot-responses",
  provider: id,
  providerMetadataKey: "moonshot",
  protocol: OpenResponses.protocol,
  endpoint: Endpoint.path("/responses", { baseURL: "https://api.moonshot.ai/v1" }),
  framing: Framing.sse,
})"#;
