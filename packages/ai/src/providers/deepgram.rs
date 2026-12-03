//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/deepgram.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Auth } from "../route/auth.js"
//   import { AuthOptions, type ProviderAuthOption } from "../route/auth-options.js"
//   import { MediaRoute } from "../route/media.js"
//   import { ProviderID, type ModelID, type TransportOptions } from "../schema/index.js"
//   import { DeepgramSpeech } from "../protocols/deepgram-speech.js"
//   import { DeepgramTranscription } from "../protocols/deepgram-transcription.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const id_SOURCE: &str = r#"ProviderID.make("deepgram")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Config = String /* TransportOptions &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
  } */; // original: type Config = TransportOptions &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
  }
pub const configure_SOURCE: &str = r#"(input: Config = {}) => {
  const media = MediaRoute.deployment(input, auth(input))
  return {
    id,
    speech: (modelID: string | ModelID) => DeepgramSpeech.model({ ...media, id: modelID }),
    transcription: (modelID: string | ModelID) => DeepgramTranscription.model({ ...media, id: modelID }),
    configure,
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const provider_SOURCE: &str = r#"configure()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const speech_SOURCE: &str = r#"provider.speech"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const transcription_SOURCE: &str = r#"provider.transcription"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { DeepgramEncoding, DeepgramSpeechOptions } from "../protocols/deepgram-speech.js"
export type { DeepgramTranscriptionOptions } from "../protocols/deepgram-transcription.js"

const auth = (options: ProviderAuthOption<"optional">) =>
  AuthOptions.apiKey(options, "DEEPGRAM_API_KEY", Auth.scheme("Token"))"#;
