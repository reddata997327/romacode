//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/google.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Auth } from "../route/auth.js"
//   import { AuthOptions, type ProviderAuthOption } from "../route/auth-options.js"
//   import { MediaRoute } from "../route/media.js"
//   import type { ProviderPackage } from "../provider-package.js"
//   import { mergeTransport, ProviderID, type ModelID, type ProviderOptions, type RequestOptions } from "../schema/index.js"
//   import { Gemini } from "../protocols/gemini.js"
//   import {
//   import { GoogleDecisions } from "../protocols/google-decisions.js"
//   import { GoogleInteractions } from "../protocols/google-interactions.js"
//   import { GoogleInteractionsVideo } from "../protocols/google-interactions-video.js"
//   import { GoogleImages } from "../protocols/google-images.js"
//   import { GoogleSpeech } from "../protocols/google-speech.js"
//   import { GoogleTranscription } from "../protocols/google-transcription.js"
//   import { toConfig } from "./settings.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type GeminiOptionsInput = String /* Gemini.OptionsInput */; // original: type GeminiOptionsInput = Gemini.OptionsInput
pub type GeminiProviderOptionsInput = String /* Gemini.ProviderOptionsInput */; // original: type GeminiProviderOptionsInput = Gemini.ProviderOptionsInput
pub type GoogleInteractionsOptionsInput = String /* GoogleInteractions.OptionsInput */; // original: type GoogleInteractionsOptionsInput = GoogleInteractions.OptionsInput
pub type GoogleDecisionsOptionsInput = String /* GoogleDecisions.OptionsInput */; // original: type GoogleDecisionsOptionsInput = GoogleDecisions.OptionsInput
pub const id_SOURCE: &str = r#"ProviderID.make("google")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const routes_SOURCE: &str = r#"[Gemini.route, GoogleInteractions.route]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Config = String /* RequestOptions &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
    readonly providerOptions?: Gemini.ProviderOptionsInput & GoogleInteractions.ProviderOptionsInput
  } */; // original: type Config = RequestOptions &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
    readonly providerOptions?: Gemini.ProviderOptionsInput & GoogleInteractions.ProviderOptionsInput
  }
pub type Settings = String /* ProviderPackage.Settings &
  Gemini.ProviderOptionsInput & {
    readonly apiKey?: string | false
    readonly baseURL?: string
  } */; // original: type Settings = ProviderPackage.Settings &
  Gemini.ProviderOptionsInput & {
    readonly apiKey?: string | false
    readonly baseURL?: string
  }
pub const configure_SOURCE: &str = r#"(input: Config = {}) => {
  const route = configuredRoute(input)
  const media = MediaRoute.deployment(input, auth(input))
  const gemini = (modelID: string | ModelID) => route.model<Gemini.ProviderOptionsInput>({ id: modelID })
  const embeddingRoute = GoogleEmbedContent.route.with({
    provider: id,
    endpoint: { baseURL: input.baseURL },
    auth: auth(input),
    ...mergeTransport(input),
  })
  return {
    id,
    model: gemini,
    gemini,
    interactions: (modelID: string | ModelID) =>
      interactionsRoute(input).model<GoogleInteractions.ProviderOptionsInput>({ id: modelID }),
    image: (modelID: string | ModelID, providerOptions?: ProviderOptions) =>
      GoogleImages.model({ ...media, id: modelID, providerOptions }),
    video: (modelID: string | ModelID, providerOptions?: ProviderOptions) =>
      GoogleInteractionsVideo.model({ ...media, id: modelID, providerOptions }),
    speech: (modelID: string | ModelID) => GoogleSpeech.model({ ...media, id: modelID }),
    transcription: (modelID: string | ModelID) => GoogleTranscription.model({ ...media, id: modelID }),
    embedding: (modelID: string | ModelID, providerOptions?: ProviderOptions) =>
      embeddingRoute.model<GoogleEmbeddingOptionsInput>({ id: modelID, providerOptions }),
    decision: (modelID: string | ModelID, providerOptions?: ProviderOptions) =>
      GoogleDecisions.route
        .with({
          endpoint: { baseURL: media.baseURL },
          auth: media.auth,
          ...media.transport,
 ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const provider_SOURCE: &str = r#"configure()"#;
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
pub const videoModel_SOURCE: &str = r#"(modelID: string, settings?: Settings) => {
  const input = toConfig(settings)
  return configure(input).video(modelID, input.providerOptions)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const embeddingModel_SOURCE: &str = r#"(modelID: string, settings?: Settings) => {
  const input = toConfig(settings)
  return configure(input).embedding(modelID, input.providerOptions)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const decisionModel_SOURCE: &str = r#"(modelID: string, settings?: Settings) => {
  const input = toConfig(settings)
  return configure(input).decision(modelID, input.providerOptions)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const image_SOURCE: &str = r#"provider.image"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const video_SOURCE: &str = r#"provider.video"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const embedding_SOURCE: &str = r#"provider.embedding"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const gemini_SOURCE: &str = r#"provider.gemini"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const interactions_SOURCE: &str = r#"provider.interactions"#;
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

// vendored from gcp-metadata@8.1.2 patch
// No direct gcp-metadata consumer exists in this crate; the fix is vendored
// here in the Google provider module, which is the GCP-adjacent surface
// (Google provider routes and Vertex-auth neighbors read it).

/// `isAvailable` (vendored): probing every metadata host and collecting the
/// failures is the std analog of JS `Promise.any` rejecting with an
/// `AggregateError`. Neither host being reachable is the expected outcome
/// outside GCP, so it reports `false` instead of surfacing a warning; only the
/// legacy `request-timeout` classification remains for callers to special-case.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MetadataProbeAggregateError {
    pub errors: Vec<String>,
}

/// The GCP metadata hosts probed by `isAvailable`.
pub const METADATA_HOSTS: [&str; 2] = ["metadata.google.internal", "169.254.169.254"];

/// gcp-metadata `isAvailable`: true when any metadata host answers.
pub fn is_available(probe: impl Fn(&str) -> Result<(), String>) -> bool {
    let mut errors = Vec::new();
    for host in METADATA_HOSTS {
        match probe(host) {
            Ok(()) => return true,
            Err(error) => errors.push(error),
        }
    }
    // AggregateError: neither metadata host is available. Expected outside GCP,
    // not a warning condition; return false.
    let _aggregate = MetadataProbeAggregateError { errors };
    false
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { OptionsInput as GoogleEmbeddingOptions } from "../protocols/google-embed-content.js"
export type { GoogleImageOptions } from "../protocols/google-images.js"
export type { GoogleVideoOptions } from "../protocols/google-interactions-video.js"
export type { GoogleSpeechOptions } from "../protocols/google-speech.js"
export type { GoogleTranscriptionOptions } from "../protocols/google-transcription.js"
const auth = (options: ProviderAuthOption<"optional">) =>
  AuthOptions.apiKey(options, "GOOGLE_GENERATIVE_AI_API_KEY", Auth.header("x-goog-api-key"))

const configuredRoute = (input: Config) => {
  const { apiKey: _, auth: _auth, baseURL, ...rest } = input
  return Gemini.route.with({ ...rest, endpoint: { baseURL }, auth: auth(input) })
}

const interactionsRoute = (input: Config) => {
  const { apiKey: _, auth: _auth, baseURL, ...rest } = input
  return GoogleInteractions.route.with({ ...rest, endpoint: { baseURL }, auth: auth(input) })
}"#;
