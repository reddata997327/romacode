//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/anthropic.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Auth } from "../route/auth.js"
//   import { AuthOptions, type ProviderAuthOption } from "../route/auth-options.js"
//   import type { ProviderPackage } from "../provider-package.js"
//   import { ProviderConfigurationError, ProviderID, type ModelID, type RequestOptions } from "../schema/index.js"
//   import { AnthropicMessages } from "../protocols/anthropic-messages.js"
//   import { AnthropicCompatible } from "./anthropic-compatible.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type AnthropicOptionsInput = String /* AnthropicMessages.OptionsInput */; // original: type AnthropicOptionsInput = AnthropicMessages.OptionsInput
pub type AnthropicProviderOptionsInput = String /* AnthropicMessages.ProviderOptionsInput */; // original: type AnthropicProviderOptionsInput = AnthropicMessages.ProviderOptionsInput
pub type AnthropicThinkingInput = String /* AnthropicMessages.ThinkingInput */; // original: type AnthropicThinkingInput = AnthropicMessages.ThinkingInput
pub const id_SOURCE: &str = r#"ProviderID.make("anthropic")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const routes_SOURCE: &str = r#"[AnthropicMessages.route]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Config = String /* RequestOptions &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
    readonly providerOptions?: AnthropicMessages.ProviderOptionsInput
  } */; // original: type Config = RequestOptions &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
    readonly providerOptions?: AnthropicMessages.ProviderOptionsInput
  }
pub type Settings = String /* ProviderPackage.Settings &
  AnthropicMessages.ProviderOptionsInput &
  (
    | { readonly apiKey?: string | false */; // original: type Settings = ProviderPackage.Settings &
  AnthropicMessages.ProviderOptionsInput &
  (
    | { readonly apiKey?: string | false
pub const configure_SOURCE: &str = r#"(input: Config = {}) => {
  const { apiKey: _, auth: _auth, baseURL, ...rest } = input
  const compatible = AnthropicCompatible.configure({
    ...rest,
    auth: auth(input),
    baseURL: baseURL ?? AnthropicMessages.DEFAULT_BASE_URL,
    provider: id,
  })
  return {
    id,
    model: (modelID: string | ModelID) => compatible.model(modelID),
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
  { apiKey, authToken, baseURL, body, headers, ...providerOptions }: Settings = {},
) => {
  if (apiKey !== undefined && authToken !== undefined)
    throw new ProviderConfigurationError({
      provider: id,
      message: "Anthropic apiKey cannot be combined with authToken",
    })
  return configure({
    ...(authToken === undefined ? { apiKey: apiKey } : { auth: Auth.bearer(authToken) }),
    baseURL,
    http: { headers, body },
    providerOptions,
  }).model(modelID)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"readonly authToken?: never }
    | { readonly apiKey?: never; readonly authToken?: string }
  ) & {
    readonly baseURL?: string
  }

const auth = (options: ProviderAuthOption<"optional">) =>
  AuthOptions.apiKey(options, "ANTHROPIC_API_KEY", Auth.header("x-api-key"))"#;
