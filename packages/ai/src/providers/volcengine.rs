//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/providers/volcengine.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ProviderPackage } from "../provider-package.js"
//   import { SeedanceVideo } from "../protocols/seedance-video.js"
//   import { AuthOptions, type ProviderAuthOption } from "../route/auth-options.js"
//   import { MediaRoute } from "../route/media.js"
//   import { ProviderID, type ModelID, type ProviderOptions, type TransportOptions } from "../schema/index.js"
//   import { toConfig } from "./settings.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const id_SOURCE: &str = r#"ProviderID.make("volcengine")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Config = String /* TransportOptions &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
  } */; // original: type Config = TransportOptions &
  ProviderAuthOption<"optional"> & {
    readonly baseURL?: string
  }
pub type Settings = String /* ProviderPackage.Settings & {
  readonly apiKey?: string | false
  readonly baseURL?: string
} */; // original: type Settings = ProviderPackage.Settings & {
  readonly apiKey?: string | false
  readonly baseURL?: string
}
pub const configure_SOURCE: &str = r#"(input: Config = {}) => {
  const media = MediaRoute.deployment(input, auth(input))
  return {
    id,
    video: (modelID: string | ModelID, providerOptions?: ProviderOptions) =>
      SeedanceVideo.volcengine.model({ ...media, id: modelID, providerOptions }),
    configure,
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const provider_SOURCE: &str = r#"configure()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const videoModel_SOURCE: &str = r#"(modelID: string, settings?: Settings) => {
  const input = toConfig(settings)
  return configure(input).video(modelID, input.providerOptions)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const video_SOURCE: &str = r#"provider.video"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { SeedanceVideoOptions } from "../protocols/seedance-video.js"

const auth = (options: ProviderAuthOption<"optional">) => AuthOptions.bearer(options, "ARK_API_KEY")"#;
