//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/elevenlabs.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Auth } from "../route/auth.js"
//   import { AuthOptions, type ProviderAuthOption } from "../route/auth-options.js"
//   import { MediaRoute } from "../route/media.js"
//   import { ProviderID, type ModelID, type TransportOptions } from "../schema/index.js"
//   import { ElevenLabsSpeech } from "../protocols/elevenlabs-speech.js"
//   import { ElevenLabsTranscription } from "../protocols/elevenlabs-transcription.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const id_SOURCE: &str = r#"ProviderID.make("elevenlabs")"#;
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
  const speech = (modelID: string | ModelID) => ElevenLabsSpeech.model({ ...media, id: modelID })
  const transcription = (modelID: string | ModelID) => ElevenLabsTranscription.model({ ...media, id: modelID })
  return {
    id,
    speech,
    transcription,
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
const _MODULE_REMAINDER: &str = r#"export type { ElevenLabsOutputFormat, ElevenLabsSpeechOptions } from "../protocols/elevenlabs-speech.js"
export type { ElevenLabsTranscriptionOptions } from "../protocols/elevenlabs-transcription.js"

const auth = (options: ProviderAuthOption<"optional">) =>
  AuthOptions.apiKey(options, "ELEVENLABS_API_KEY", Auth.header("xi-api-key"))"#;
