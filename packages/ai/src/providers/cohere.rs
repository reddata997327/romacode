//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/cohere.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { CohereChat } from "../protocols/cohere-chat.js"
//   import { OpenAIChat } from "../protocols/openai-chat.js"
//   import { OpenAIEmbeddings } from "../protocols/openai-embeddings.js"
//   import { Route } from "../route/client.js"
//   import { Endpoint } from "../route/endpoint.js"
//   import type { ProviderAuthOption } from "../route/auth-options.js"
//   import { mergeTransport, ProviderID, type ModelID, type OpenString, type RequestOptions } from "../schema/index.js"
//   import type { ProviderPackage } from "../provider-package.js"
//   import { bearerRouteDefaults, toConfig } from "./settings.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const id_SOURCE: &str = r#"ProviderID.make("cohere")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatOptionsInput {
    pub reasoningEffort: Option<String /* OpenString<"none" | "high"> */>,
}
pub type ProviderOptions = String /* CohereChat.ProviderOptionsInput & ChatOptionsInput */; // original: type ProviderOptions = CohereChat.ProviderOptionsInput & ChatOptionsInput
pub type Config = String /* Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
    readonly providerOptions?: ProviderOptions
  } */; // original: type Config = Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
    readonly providerOptions?: ProviderOptions
  }
pub type Settings = String /* CohereChat.ProviderOptionsInput> = ProviderPackage.Settings &
  Options & { readonly apiKey?: string | false */; // original: type Settings = CohereChat.ProviderOptionsInput> = ProviderPackage.Settings &
  Options & { readonly apiKey?: string | false
pub const route_SOURCE: &str = r#"CohereChat.route"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const chatRoute_SOURCE: &str = r#"Route.make({
  id: "cohere-chat-completions",
  provider: id,
  providerMetadataKey: "cohere",
  protocol: OpenAIChat.protocol,
  endpoint: Endpoint.path("/chat/completions", { baseURL: COMPATIBILITY_BASE_URL }),
  framing: OpenAIChat.framing,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const routes_SOURCE: &str = r#"[route, chatRoute]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const configure_SOURCE: &str = r#"(input: Config = {}) => {
  const options = bearerRouteDefaults(input, "COHERE_API_KEY", CohereChat.DEFAULT_BASE_URL)
  const native = route.with(options)
  const compatibility = { ...options, endpoint: { baseURL: input.baseURL ?? COMPATIBILITY_BASE_URL } }
  const chat = chatRoute.with(compatibility)
  const embeddingRoute = OpenAIEmbeddings.route.with({
    provider: id,
    endpoint: compatibility.endpoint,
    auth: options.auth,
    ...mergeTransport(input),
  })
  return {
    id,
    model: (modelID: string | ModelID) => native.model<CohereChat.ProviderOptionsInput>({ id: modelID }),
    chat: (modelID: string | ModelID) =>
      chat.model<ChatOptionsInput>({
        id: modelID,
        compatibility: {
          maxTokensField: "max_tokens",
          reasoningField: "reasoning_content",
        },
        capabilities: { tools: { strict: false } },
      }),
    /** Embeddings through the OpenAI-compatible API"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const provider_SOURCE: &str = r#"configure()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const chat_SOURCE: &str = r#"provider.chat"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const embedding_SOURCE: &str = r#"provider.embedding"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const model_SOURCE: &str = r#"(modelID, settings) =>
  configure(toConfig(settings)).model(modelID)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const embeddingModel_SOURCE: &str = r#"(modelID: string, settings?: Settings<Readonly<Record<string, unknown>>>) => {
  const input = toConfig(settings)
  return configure(input).embedding(modelID, input.providerOptions)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const COMPATIBILITY_BASE_URL = "https://api.cohere.ai/compatibility/v1"
 readonly baseURL?: string }

 the native `/v2/embed` API is not wired up. */
    embedding: (modelID: string | ModelID, providerOptions?: Readonly<Record<string, unknown>>) =>
      embeddingRoute.model({ id: modelID, providerOptions }),
    configure,
  }
}"#;
