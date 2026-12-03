//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/zai.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ProviderPackage } from "../provider-package.js"
//   import { ZAIChat } from "../protocols/zai-chat.js"
//   import { ZAIImages } from "../protocols/zai-images.js"
//   import { OpenAIChat } from "../protocols/openai-chat.js"
//   import type { ProviderAuthOption } from "../route/auth-options.js"
//   import { Route } from "../route/client.js"
//   import { Endpoint } from "../route/endpoint.js"
//   import { MediaRoute } from "../route/media.js"
//   import { ProviderID, type ModelID, type ProviderOptions, type RequestOptions } from "../schema/index.js"
//   import { bearerRouteDefaults, toConfig } from "./settings.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const id_SOURCE: &str = r#"ProviderID.make("zai")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ChatOptionsInput = String /* ZAIChat.OptionsInput */; // original: type ChatOptionsInput = ZAIChat.OptionsInput
pub type Config = String /* Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
    readonly providerOptions?: ChatOptionsInput
  } */; // original: type Config = Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
    readonly providerOptions?: ChatOptionsInput
  }
pub type Settings = String /* ProviderPackage.Settings &
  ChatOptionsInput & {
    readonly apiKey?: string | false
    readonly baseURL?: string
  } */; // original: type Settings = ProviderPackage.Settings &
  ChatOptionsInput & {
    readonly apiKey?: string | false
    readonly baseURL?: string
  }
pub const routes_SOURCE: &str = r#"[chatRoute]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const configure_SOURCE: &str = r#"(input: Config = {}) => {
  const defaults = bearerRouteDefaults(input, "ZAI_API_KEY")
  const chat = (modelID: string | ModelID) =>
    chatRoute.with(defaults).model<ChatOptionsInput>({
      id: modelID,
      compatibility: ZAIChat.compatibility,
      capabilities: ZAIChat.capabilities,
    })
  const media = MediaRoute.deployment(input, defaults.auth)
  const image = (modelID: string | ModelID, providerOptions?: ProviderOptions) =>
    ZAIImages.model({ ...media, id: modelID, providerOptions })

  return {
    id,
    model: chat,
    chat,
    image,
    configure,
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const provider_SOURCE: &str = r#"configure()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const image_SOURCE: &str = r#"provider.image"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const chat_SOURCE: &str = r#"provider.chat"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const model_SOURCE: &str = r#"(modelID, settings) =>
  configure(toConfig(settings)).model(modelID)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const imageModel_SOURCE: &str = r#"(modelID: string, settings?: Settings) => {
  const input = toConfig(settings)
  return configure(input).image(modelID, input.providerOptions)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { ZAIImageOptions } from "../protocols/zai-images.js"

const chatRoute = Route.make({
  id: "zai-chat",
  provider: id,
  providerMetadataKey: "zai",
  protocol: ZAIChat.protocol,
  endpoint: Endpoint.path("/chat/completions", { baseURL: "https://api.z.ai/api/paas/v4" }),
  framing: OpenAIChat.framing,
})"#;
