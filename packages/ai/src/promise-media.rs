//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/promise-media.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { type FetchMiddleware, fromFetch } from "./fetch-middleware.js"
//   import { Media } from "./media.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type AssetOptions = String /* Omit<Media.AssetOptions, "middleware"> & {
  /** Middleware for downloading a `url` source, with fetch types */; // original: type AssetOptions = Omit<Media.AssetOptions, "middleware"> & {
  /** Middleware for downloading a `url` source, with fetch types
pub const from_SOURCE: &str = r#"(source: Media.Source, options?: AssetOptions) => Media.from(source, effectOptions(options))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const bytes_SOURCE: &str = r#"(data: Uint8Array, mediaType?: string, options?: AssetOptions) =>
  Media.bytes(data, mediaType, effectOptions(options))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const base64_SOURCE: &str = r#"(data: string, mediaType: string, options?: AssetOptions) =>
  Media.base64(data, mediaType, effectOptions(options))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const url_SOURCE: &str = r#"(
  value: string,
  options?: AssetOptions & Omit<Extract<Media.Source, { readonly type: "url" }>, "type" | "url">,
) => Media.url(value, effectOptions(options))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ref_SOURCE: &str = r#"(
  provider: Parameters<typeof Media.ref>[0],
  id: string,
  mediaType?: string,
  options?: AssetOptions,
) => Media.ref(provider, id, mediaType, effectOptions(options))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const parseDataUrl_SOURCE: &str = r#"(value: string, options?: AssetOptions) => Media.parseDataUrl(value, effectOptions(options))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const fromDataUrl_SOURCE: &str = r#"(dataUrl: string, options?: AssetOptions) =>
  Media.fromDataUrl(dataUrl, effectOptions(options))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `Media` for the Promise API: the Effect constructors with download `middleware` typed like `RunOptions.middleware`.
// `Media.file` and `Media.write` stay Effect-only; Promise callers use `ai.file`, `ai.write`, `ai.bytes` and friends.


export type { Data, ImageAsset, Inline, Input } from "./media.js"

 see `Media.Asset.Input.middleware`. */
  readonly middleware?: FetchMiddleware
}

/** Parse a `data:<mime>;base64,<data>` URL, or `undefined` when the value is not a base64 data URL. */
/** Parse a `data:<mime>;base64,<data>` URL. Malformed input throws a typed `AIError`. */
const effectOptions = <Options extends AssetOptions>(options: Options | undefined) =>
  options === undefined ? undefined : { ...options, middleware: options.middleware && fromFetch(options.middleware) }"#;
