//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/openai.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { AuthOptions, type ProviderAuthOption } from "../route/auth-options.js"
//   import type { Route, CompactionOperations } from "../route/client.js"
//   import { MediaRoute } from "../route/media.js"
//   import type { ProviderPackage } from "../provider-package.js"
//   import {
//   import * as OpenAIChat from "../protocols/openai-chat.js"
//   import * as OpenAIResponses from "../protocols/openai-responses.js"
//   import { withOpenAIOptions, type OpenAIProviderOptionsInput } from "./openai-options.js"
//   import { OpenAIImages } from "../protocols/openai-images.js"
//   import { OpenAISpeech } from "../protocols/openai-speech.js"
//   import { OpenAITranscription } from "../protocols/openai-transcription.js"
//   import { OpenAIDecisions, type OptionsInput as OpenAIDecisionOptionsInput } from "../protocols/openai-decisions.js"
//   import { OpenAIEmbeddings, type OptionsInput as OpenAIEmbeddingOptionsInput } from "../protocols/openai-embeddings.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const id_SOURCE: &str = r#"ProviderID.make("openai")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const routes_SOURCE: &str = r#"[OpenAIResponses.route, OpenAIChat.route]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Config = String /* RequestOptions &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
    readonly queryParams?: Record<string, string>
    readonly providerOptions?: OpenAIProviderOptionsInput
  } */; // original: type Config = RequestOptions &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
    readonly queryParams?: Record<string, string>
    readonly providerOptions?: OpenAIProviderOptionsInput
  }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImageGenerationOptions {
    pub action: Option<String /* OpenString<"auto" | "generate" | "edit"> */>,
    pub background: Option<String /* OpenString<"auto" | "opaque" | "transparent"> */>,
    pub inputFidelity: Option<String /* OpenString<"low" | "high"> */>,
    pub outputCompression: Option<f64>,
    pub outputFormat: Option<String /* OpenString<"png" | "jpeg" | "webp"> */>,
    pub partialImages: Option<f64>,
    pub quality: Option<String /* OpenString<"auto" | "low" | "medium" | "high" | "standard" | "hd"> */>,
    pub size: Option<String /* OpenString< */>,
}
pub const imageGeneration_SOURCE: &str = r#"(options: ImageGenerationOptions = {}) =>
  ToolDefinition.make({
    name: "image_generation",
    description: "Generate or edit an image using OpenAI's hosted image generation tool.",
    inputSchema: { type: "object", properties: {}, additionalProperties: false },
    native: {
      openai: {
        type: "image_generation",
        action: options.action,
        background: options.background,
        input_fidelity: options.inputFidelity,
        output_compression: options.outputCompression,
        output_format: options.outputFormat,
        partial_images: options.partialImages,
        quality: options.quality,
        size: options.size,
      },
    },
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Settings = String /* ProviderPackage.Settings &
  OpenAIProviderOptionsInput & {
    readonly apiKey?: string | false
    readonly baseURL?: string
    readonly organization?: string
    readonly project?: string
    readonly queryParams?: Readonly<Record<string, string>>
  } */; // original: type Settings = ProviderPackage.Settings &
  OpenAIProviderOptionsInput & {
    readonly apiKey?: string | false
    readonly baseURL?: string
    readonly organization?: string
    readonly project?: string
    readonly queryParams?: Readonly<Record<string, string>>
  }
pub const configure_SOURCE: &str = r#"(input: Config = {}) => {
  const responsesRoute = configuredRoute(OpenAIResponses.route, input)
  const chatRoute = configuredRoute(OpenAIChat.route, input)
  const modelDefaults = defaults(input)
  const responses = (id: string | ModelID) =>
    responsesRoute.with(withOpenAIOptions(id, modelDefaults)).model<OpenAIProviderOptionsInput>({ id })
  const chat = (id: string | ModelID) =>
    chatRoute.with(withOpenAIOptions(id, modelDefaults)).model<OpenAIProviderOptionsInput>({
      id,
      capabilities: { cache: { affinity: true } },
    })
  const media = MediaRoute.deployment(
    { ...mergeTransport(input, { http: { query: input.queryParams } }), baseURL: input.baseURL },
    auth(input),
  )
  // The ChatGPT backend (ChatGPT sign-in) rejects multipart image edits with "Unsupported content type".
  const imageInput = media.baseURL?.startsWith("https://chatgpt.com/") ? "json-edits" : undefined
  const image = (modelID: string | ModelID, providerOptions?: ProviderOptions) =>
    OpenAIImages.model({ ...media, id: modelID, providerOptions, imageInput })
  const speech = (modelID: string | ModelID) => OpenAISpeech.model({ ...media, id: modelID })
  const transcription = (modelID: string | ModelID) => OpenAITranscription.model({ ...media, id: modelID })
  const decisionRoute = OpenAIDecisions.route.with({
    endpoint: { baseURL: media.baseURL },
    auth: media.auth,
    ...media.transport,
  })
  const decision = (modelID: string | ModelID, providerOptions?: ProviderOption ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const provider_SOURCE: &str = r#"configure()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const model_SOURCE: &str = r#"(modelID, settings) => {
  return configure(config(settings)).responses(modelID)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const chatModel_SOURCE: &str = r#"(modelID, settings) =>
  configure(config(settings)).chat(modelID)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const imageModel_SOURCE: &str = r#"(modelID: string, settings?: Settings) => {
  const input = config(settings)
  return configure(input).image(modelID, input.providerOptions)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const decisionModel_SOURCE: &str = r#"(modelID: string, settings?: Settings) => {
  const input = config(settings)
  return configure(input).decision(modelID, input.providerOptions)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const embeddingModel_SOURCE: &str = r#"(modelID: string, settings?: Settings) => {
  const input = config(settings)
  return configure(input).embedding(modelID, input.providerOptions)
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
pub const speech_SOURCE: &str = r#"provider.speech"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const transcription_SOURCE: &str = r#"provider.transcription"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const decision_SOURCE: &str = r#"provider.decision"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const embedding_SOURCE: &str = r#"provider.embedding"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { OpenAIOptionsInput, OpenAIResponseIncludable, OpenAIServiceTier } from "./openai-options.js"
export type { OpenAIImageOptions } from "../protocols/openai-images.js"
export type { OpenAISpeechOptions } from "../protocols/openai-speech.js"
export type { OpenAITranscriptionOptions } from "../protocols/openai-transcription.js"
export type { OptionsInput as OpenAIDecisionOptions } from "../protocols/openai-decisions.js"
export type { OptionsInput as OpenAIEmbeddingOptions } from "../protocols/openai-embeddings.js"

// This provider facade wraps the lower-level Responses and Chat model factories
// with OpenAI-specific conveniences: typed options, API-key sugar, env fallback,
// and default option normalization.


const auth = (options: ProviderAuthOption<"optional">) => AuthOptions.bearer(options, "OPENAI_API_KEY")

const defaults = (input: Config) => {
  const { apiKey: _, auth: _auth, baseURL: _baseURL, queryParams: _queryParams, ...rest } = input
  return rest
}

const configuredRoute = <Body, Prepared, Compact extends CompactionOperations | undefined>(
  route: Route<Body, Prepared, Compact>,
  input: Config,
) =>
  route.with({
    auth: auth(input),
    endpoint: { baseURL: input.baseURL, query: input.queryParams },
  })

const config = ({
  apiKey,
  baseURL,
  body,
  headers: given,
  organization,
  project,
  queryParams,
  ...providerOptions
}: Settings = {}): Config => {
  const headers = {
    ...(organization === undefined ? {} : { "OpenAI-Organization": organization }),
    ...(project === undefined ? {} : { "OpenAI-Project": project }),
    ...given,
  }
  return {
    apiKey,
    baseURL,
    http: { headers: Object.keys(headers).length === 0 ? undefined : headers, body },
    providerOptions,
    queryParams,
  }
}"#;
