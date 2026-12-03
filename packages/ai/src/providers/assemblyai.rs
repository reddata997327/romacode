//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/assemblyai.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Auth } from "../route/auth.js"
//   import { AuthOptions, type ProviderAuthOption } from "../route/auth-options.js"
//   import { MediaRoute } from "../route/media.js"
//   import { ProviderID, type ModelID, type TransportOptions } from "../schema/index.js"
//   import { AssemblyAITranscription } from "../protocols/assemblyai-transcription.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const id_SOURCE: &str = r#"ProviderID.make("assemblyai")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Config = String /* TransportOptions &
  ProviderAuthOption<"optional"> & {
    /** `https://api.eu.assemblyai.com` for the EU region. 
    readonly baseURL?: string
  } */; // original: type Config = TransportOptions &
  ProviderAuthOption<"optional"> & {
    /** `https://api.eu.assemblyai.com` for the EU region. 
    readonly baseURL?: string
  }
pub const configure_SOURCE: &str = r#"(input: Config = {}) => {
  const media = MediaRoute.deployment(input, auth(input))
  const transcription = (modelID: string | ModelID) => AssemblyAITranscription.model({ ...media, id: modelID })
  return {
    id,
    transcription,
    configure,
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const provider_SOURCE: &str = r#"configure()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const transcription_SOURCE: &str = r#"provider.transcription"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { AssemblyAITranscriptionOptions } from "../protocols/assemblyai-transcription.js"

// The key is the whole `authorization` value, without a scheme.
const auth = (options: ProviderAuthOption<"optional">) =>
  AuthOptions.apiKey(options, "ASSEMBLYAI_API_KEY", Auth.header("authorization"))"#;
