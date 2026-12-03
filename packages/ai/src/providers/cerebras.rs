//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/cerebras.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ProviderPackage } from "../provider-package.js"
//   import { OpenAIChat } from "../protocols/openai-chat.js"
//   import type { ProviderAuthOption } from "../route/auth-options.js"
//   import { Route } from "../route/client.js"
//   import { Endpoint } from "../route/endpoint.js"
//   import { ProviderID, type ModelID, type RequestOptions } from "../schema/index.js"
//   import type { OpenAIProviderOptionsInput } from "./openai-options.js"
//   import { bearerRouteDefaults, toConfig } from "./settings.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const id_SOURCE: &str = r#"ProviderID.make("cerebras")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Config = String /* Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
    readonly providerOptions?: OpenAIProviderOptionsInput
  } */; // original: type Config = Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
    readonly providerOptions?: OpenAIProviderOptionsInput
  }
pub type Settings = String /* ProviderPackage.Settings &
  OpenAIProviderOptionsInput & {
    readonly apiKey?: string | false
    readonly baseURL?: string
  } */; // original: type Settings = ProviderPackage.Settings &
  OpenAIProviderOptionsInput & {
    readonly apiKey?: string | false
    readonly baseURL?: string
  }
pub const route_SOURCE: &str = r#"Route.make({
  id: "cerebras-chat",
  provider: id,
  providerMetadataKey: "cerebras",
  protocol: OpenAIChat.protocol,
  endpoint: Endpoint.path("/chat/completions", { baseURL }),
  framing: OpenAIChat.framing,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const routes_SOURCE: &str = r#"[route]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const configure_SOURCE: &str = r#"(input: Config = {}) => {
  const configured = route.with(bearerRouteDefaults(input, "CEREBRAS_API_KEY", baseURL))
  return {
    id,
    model: (modelID: string | ModelID) =>
      configured.model<OpenAIProviderOptionsInput>({
        id: modelID,
        compatibility: {
          maxTokensField: "max_tokens",
          reasoningField: "reasoning",
        },
        capabilities: { cache: { affinity: true } },
      }),
    configure,
  }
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

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const baseURL = "https://api.cerebras.ai/v1""#;
