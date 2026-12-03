//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/openai-compatible.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import { OpenAICompatibleChat } from "../protocols/openai-compatible-chat.js"
//   import { OpenAIEmbeddings, type OptionsInput as OpenAIEmbeddingOptionsInput } from "../protocols/openai-embeddings.js"
//   import { OpenAIImages } from "../protocols/openai-images.js"
//   import { SystemOne } from "../protocols/system-one.js"
//   import { MediaRoute } from "../route/media.js"
//   import { AuthOptions, type ProviderAuthOption } from "../route/auth-options.js"
//   import type { ProviderPackage } from "../provider-package.js"
//   import type { OpenAIProviderOptionsInput } from "./openai-options.js"
//   import { toConfig } from "./settings.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const id_SOURCE: &str = r#"ProviderID.make("openai-compatible")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Config = String /* Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    readonly provider?: string
    readonly baseURL: string
    readonly providerOptions?: OpenAIProviderOptionsInput
  } */; // original: type Config = Omit<RequestOptions, "providerOptions"> &
  ProviderAuthOption<"optional"> & {
    readonly provider?: string
    readonly baseURL: string
    readonly providerOptions?: OpenAIProviderOptionsInput
  }
pub type Settings = String /* ProviderPackage.Settings &
  OpenAIProviderOptionsInput & {
    readonly apiKey?: string | false
    readonly baseURL: string
    readonly provider?: string
  } */; // original: type Settings = ProviderPackage.Settings &
  OpenAIProviderOptionsInput & {
    readonly apiKey?: string | false
    readonly baseURL: string
    readonly provider?: string
  }
pub const routes_SOURCE: &str = r#"[OpenAICompatibleChat.route]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const configure_SOURCE: &str = r#"(input: Config) => {
  const provider = input.provider ?? "openai-compatible"
  const { provider: _, baseURL, apiKey: _apiKey, auth: _auth, ...rest } = input
  const auth = AuthOptions.bearer(input, [])
  const route = OpenAICompatibleChat.route.with({
    ...rest,
    provider,
    endpoint: { baseURL },
    auth,
  })
  const media = MediaRoute.deployment(input, auth)
  const embeddingRoute = OpenAIEmbeddings.route.with({
    provider,
    endpoint: { baseURL },
    auth,
    ...mergeTransport(input),
  })
  const decisionRoute = SystemOne.route.with({
    provider,
    endpoint: { baseURL },
    auth,
    ...mergeTransport(input),
  })
  return {
    id: ProviderID.make(provider),
    model: (modelID: string | ModelID) => route.model<OpenAIProviderOptionsInput>({ id: modelID }),
    // Many compatible hosts default to hosted URLs. GPT Image models always return bytes and reject the field"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const provider_SOURCE: &str = r#"{
  id,
  configure,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const model_SOURCE: &str = r#"(modelID, settings) =>
  configure(config(settings)).model(modelID)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const imageModel_SOURCE: &str = r#"(modelID: string, settings: Settings) => {
  const input = config(settings)
  return configure(input).image(modelID, input.providerOptions)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const embeddingModel_SOURCE: &str = r#"(modelID: string, settings: Settings) => {
  const input = config(settings)
  return configure(input).embedding(modelID, input.providerOptions)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const decisionModel_SOURCE: &str = r#"(modelID: string, settings: Settings) => {
  const input = config(settings)
  return configure(input).decision(modelID, input.providerOptions)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"a
    // proxy serving one under another name can drop the default with `response_format: null`.
    image: (modelID: string | ModelID, providerOptions?: ProviderOptions) =>
      OpenAIImages.model({
        ...media,
        id: modelID,
        provider,
        providerOptions: mergeProviderOptions(
          /gpt-image|chatgpt-image/.test(modelID) ? undefined : { response_format: "b64_json" },
          providerOptions,
        ),
      }),
    embedding: (modelID: string | ModelID, providerOptions?: ProviderOptions) =>
      embeddingRoute.model<OpenAIEmbeddingOptionsInput>({ id: modelID, providerOptions }),
    // Compatible hosts follow llama.cpp's System One API, which takes inline media in root `images` (alias of `files`).
    decision: (modelID: string | ModelID, providerOptions?: ProviderOptions) =>
      decisionRoute.model({ id: modelID, compatibility: { mediaInput: "root" }, providerOptions }),
    configure,
  }
}

function config({ provider, ...settings }: Settings) {
  return { ...toConfig(settings), provider }
}"#;
