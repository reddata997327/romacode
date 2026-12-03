//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/anthropic-compatible.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ProviderPackage } from "../provider-package.js"
//   import { AnthropicMessages } from "../protocols/anthropic-messages.js"
//   import { Auth } from "../route/auth.js"
//   import { AuthOptions, type ProviderAuthOption } from "../route/auth-options.js"
//   import { ProviderConfigurationError, ProviderID, type ModelID, type RequestOptions } from "../schema/index.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type AnthropicOptionsInput = String /* AnthropicMessages.OptionsInput */; // original: type AnthropicOptionsInput = AnthropicMessages.OptionsInput
pub type AnthropicProviderOptionsInput = String /* AnthropicMessages.ProviderOptionsInput */; // original: type AnthropicProviderOptionsInput = AnthropicMessages.ProviderOptionsInput
pub type AnthropicThinkingInput = String /* AnthropicMessages.ThinkingInput */; // original: type AnthropicThinkingInput = AnthropicMessages.ThinkingInput
pub const id_SOURCE: &str = r#"ProviderID.make("anthropic-compatible")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Config = String /* RequestOptions &
  ProviderAuthOption<"optional"> & {
    readonly provider?: string
    readonly baseURL: string
    readonly providerOptions?: AnthropicMessages.ProviderOptionsInput
  } */; // original: type Config = RequestOptions &
  ProviderAuthOption<"optional"> & {
    readonly provider?: string
    readonly baseURL: string
    readonly providerOptions?: AnthropicMessages.ProviderOptionsInput
  }
pub type Settings = String /* ProviderPackage.Settings &
  AnthropicMessages.ProviderOptionsInput &
  (
    | { readonly apiKey?: string | false */; // original: type Settings = ProviderPackage.Settings &
  AnthropicMessages.ProviderOptionsInput &
  (
    | { readonly apiKey?: string | false
pub const routes_SOURCE: &str = r#"[compatibleRoute]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const configure_SOURCE: &str = r#"(input: Config) => {
  const provider = input.provider ?? "anthropic-compatible"
  if (!input.baseURL)
    throw new ProviderConfigurationError({
      provider: ProviderID.make(provider),
      message: "Anthropic-compatible providers require a baseURL",
    })
  const { provider: _, baseURL, apiKey: _apiKey, auth: _auth, ...rest } = input
  const route = (provider === "anthropic" ? AnthropicMessages.route : compatibleRoute).with({
    ...rest,
    provider,
    endpoint: { baseURL },
    auth: auth(input),
  })
  return {
    id: ProviderID.make(provider),
    model: (modelID: string | ModelID) => route.model<AnthropicMessages.ProviderOptionsInput>({ id: modelID }),
    configure,
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const provider_SOURCE: &str = r#"{
  id,
  configure,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const model_SOURCE: &str = r#"(
  modelID,
  { apiKey, authToken, baseURL, body, headers, provider, ...providerOptions },
) => {
  if (apiKey !== undefined && authToken !== undefined)
    throw new ProviderConfigurationError({
      provider: ProviderID.make(provider ?? id),
      message: "Anthropic-compatible apiKey cannot be combined with authToken",
    })
  return configure({
    ...(authToken === undefined ? { apiKey: apiKey } : { auth: Auth.bearer(authToken) }),
    baseURL,
    http: { headers, body },
    provider,
    providerOptions,
  }).model(modelID)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"readonly authToken?: never }
    | { readonly apiKey?: never; readonly authToken?: string }
  ) & {
    readonly baseURL: string
    readonly provider?: string
  }

const compatibleRoute = AnthropicMessages.route.with({ id: "anthropic-compatible-messages", provider: id })
const auth = (input: ProviderAuthOption<"optional">) => AuthOptions.apiKey(input, [], Auth.header("x-api-key"))"#;
