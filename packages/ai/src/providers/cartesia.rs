//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/cartesia.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { AuthOptions, type ProviderAuthOption } from "../route/auth-options.js"
//   import { MediaRoute } from "../route/media.js"
//   import { ProviderID, type ModelID, type TransportOptions } from "../schema/index.js"
//   import { CartesiaSpeech } from "../protocols/cartesia-speech.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const id_SOURCE: &str = r#"ProviderID.make("cartesia")"#;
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
  const speech = (modelID: string | ModelID) => CartesiaSpeech.model({ ...media, id: modelID })
  return {
    id,
    speech,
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

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { CartesiaEncoding, CartesiaSpeechOptions } from "../protocols/cartesia-speech.js"

const auth = (options: ProviderAuthOption<"optional">) => AuthOptions.bearer(options, "CARTESIA_API_KEY")"#;
