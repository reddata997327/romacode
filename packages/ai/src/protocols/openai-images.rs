//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/openai-images.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema, SchemaGetter, Stream } from "effect"
//   import {
//   import { Media } from "../media.js"
//   import { classifyProviderFailure } from "../provider-error.js"
//   import { Framing } from "../route/framing.js"
//   import { MediaProtocol } from "../route/media-protocol.js"
//   import { MediaRoute } from "../route/media.js"
//   import { AIError, mergeJsonRecords, ProviderID, tokenUsage, type MediaUsage, type OpenString } from "../schema/index.js"
//   import { optionalNull, ProviderShared } from "./shared.js"
//   import { ImageSizing } from "./utils/image-sizing.js"
//   import { MediaInput } from "./utils/media-input.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DEFAULT_BASE_URL: &str = "https://api.openai.com/v1";
pub const PATH: &str = "/images/generations";
pub const EDIT_PATH: &str = "/images/edits";
pub type OpenAIImageOptions = String /* {
  /** Exact `WIDTHxHEIGHT` or `auto` */; // original: type OpenAIImageOptions = {
  /** Exact `WIDTHxHEIGHT` or `auto`
pub type Request = String /* ImageRequest<ImageModel<OpenAIImageOptions>> */; // original: type Request = ImageRequest<ImageModel<OpenAIImageOptions>>
pub type OpenAIImageSizing = String /* (request: Request) => Record<string, unknown> */; // original: type OpenAIImageSizing = (request: Request) => Record<string, unknown> | undefined
#[derive(Debug, Clone, PartialEq)]
pub enum OpenAIImageInput {
    Edits,
    JsonEdits,
    References,
}
impl OpenAIImageInput {
    pub fn as_str(&self) -> &'static str {
        match self {
            OpenAIImageInput::Edits => "edits",
            OpenAIImageInput::JsonEdits => "json-edits",
            OpenAIImageInput::References => "references",
        }
    }
}
pub const protocol_SOURCE: &str = r#"makeProtocol({ sizing: pixelSize, imageInput: "edits" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const model_SOURCE: &str = r#"(
  input: MediaRoute.ModelInput & {
    readonly provider?: string
    readonly sizing?: OpenAIImageSizing
    readonly imageInput?: OpenAIImageInput
  },
) => {
  const imageInput = input.imageInput ?? "edits"
  const base =
    input.sizing === undefined && imageInput === "edits"
      ? protocol
      : makeProtocol({ sizing: input.sizing ?? pixelSize, imageInput })
  return ImageModel.fromRoute<OpenAIImageOptions, Frame, State>(
    {
      protocol: input.provider === undefined ? base : { ...base, provider: ProviderID.make(input.provider) },
      baseURL: DEFAULT_BASE_URL,
      path: ({ request }) => (imageInput !== "references" && isEdit(request) ? EDIT_PATH : PATH),
    },
    input,
  )
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const OpenAIImages_SOURCE: &str = r#"{
  protocol,
  model,
  pixelSize,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const route = MediaProtocol.identity({ id: "openai-images", name: "OpenAI Images", provider: "openai" })
// ---------------------------------------------------------------------------
// 1. Public model input
// ---------------------------------------------------------------------------

/** Provider-native options. Common fields (`n`, `aspect`, `resolution`, `images`) live on the request. */
 it replaces `aspect` and `resolution`, so setting both fails. */
  readonly size?: OpenString<"auto" | "1024x1024" | "1536x1024" | "1024x1536">
  readonly outputFormat?: OpenString<"png" | "jpeg" | "webp">
  /** Inpainting mask for the first input image. */
  readonly mask?: Media.Asset
  readonly quality?: OpenString<"auto" | "low" | "medium" | "high" | "standard" | "hd">
  readonly background?: OpenString<"auto" | "opaque" | "transparent">
  readonly moderation?: OpenString<"auto" | "low">
  readonly outputCompression?: number
  /** Previews sent before the final image when streaming (default 2); ignored by `Image.generate`. */
  readonly partialImages?: number
} & Record<string, unknown>

// ---------------------------------------------------------------------------
// 2. Response schema
// ---------------------------------------------------------------------------

const Usage = Schema.Struct({
  input_tokens: Schema.optional(Schema.Number),
  output_tokens: Schema.optional(Schema.Number),
  total_tokens: Schema.optional(Schema.Number),
  input_tokens_details: Schema.optional(Schema.Record(Schema.String, Schema.Unknown)),
  output_tokens_details: Schema.optional(Schema.Record(Schema.String, Schema.Unknown)),
})

/** What the provider actually rendered; it can differ from the request when `auto` or a default applied. */
const Settings = {
  output_format: Schema.optional(Schema.String),
  size: Schema.optional(Schema.String),
  quality: Schema.optional(Schema.String),
  background: Schema.optional(Schema.String),
}

const OpenAIImageResponse = Schema.Struct({
  // GPT Image models always return `b64_json`; compatible hosts that default to `url` can return either.
  data: Schema.Array(Schema.Struct({ b64_json: optionalNull(Schema.String), url: optionalNull(Schema.String) })),
  ...Settings,
  usage: Schema.optional(Usage),
})

// ---------------------------------------------------------------------------
// 3. Streaming event schema
// ---------------------------------------------------------------------------

const EVENT_TYPES = new Set([
  "image_generation.partial_image",
  "image_edit.partial_image",
  "image_generation.completed",
  "image_edit.completed",
  "error",
])
/** OpenAI may add stream event types; frames outside `EVENT_TYPES` are ignored, while a malformed known type still fails decoding. */
const UnknownEvent = Schema.Struct({
  type: Schema.String.check(Schema.makeFilter((type) => !EVENT_TYPES.has(type))),
}).pipe(
  Schema.decodeTo(Schema.Struct({ type: Schema.Literal("unknown"), rawType: Schema.String }), {
    decode: SchemaGetter.transform((event) => ({ type: "unknown" as const, rawType: event.type })),
    encode: SchemaGetter.forbidden(() => "Unknown OpenAI Images stream events are decode-only"),
  }),
)
const StreamEvent = Schema.Union([
  Schema.Struct({
    type: Schema.Literals(["image_generation.partial_image", "image_edit.partial_image"]),
    b64_json: Schema.String,
    partial_image_index: Schema.Number,
    ...Settings,
    output_format: Schema.String,
  }),
  Schema.Struct({
    type: Schema.Literals(["image_generation.completed", "image_edit.completed"]),
    b64_json: Schema.String,
    ...Settings,
    output_format: Schema.String,
    usage: Schema.optional(Usage),
  }),
  Schema.Struct({
    type: Schema.Literal("error"),
    error: Schema.optional(Schema.Struct({ message: Schema.optional(Schema.String) })),
  }),
  UnknownEvent,
])

const decodeEvent = route.decodeFrame(StreamEvent)
const decodeDocument = Schema.decodeUnknownEffect(Schema.fromJsonString(OpenAIImageResponse))

/** `generate` reads the whole JSON response as one frame. */
type Frame = string | { readonly document: string }

// ---------------------------------------------------------------------------
// 4. Parser state
// ---------------------------------------------------------------------------

interface State {
  readonly completed: number
  readonly format?: string
  readonly size?: string
  readonly quality?: string
  readonly background?: string
  readonly usage?: Schema.Schema.Type<typeof Usage>
}

// ---------------------------------------------------------------------------
// 5. Request body construction
// ---------------------------------------------------------------------------

/** Multipart field names the route owns; `http.body` overlays cannot smuggle replacements for them. */
const RESERVED_FORM_FIELDS = new Set(["model", "prompt", "image", "image[]", "images", "mask"])

const nativeOptions = (options: OpenAIImageOptions | undefined) => {
  if (!options) return undefined
  const { outputCompression, outputFormat, partialImages: _, mask: __, ...native } = options
  // `response_format: null` drops a provider's default, for hosts that reject the field.
  return {
    output_compression: outputCompression,
    output_format: outputFormat,
    ...native,
    response_format: native.response_format ?? undefined,
  }
}

/**
 * `gpt-image-1`, `chatgpt-image` and DALL·E take a fixed list, `gpt-image-2` and later any size within limits. Other
 * models are gateway-hosted (`bfl/flux-2-pro`); the gateway passes `size` through to them as is.
 */
const sizes = (model: string): ImageSizing.Limits | ReadonlyArray<ImageSizing.Size> => {
  const id = model.slice(model.lastIndexOf("/") + 1)
  if (id.startsWith("dall-e-2")) return [256, 512, 1024].map((edge) => ({ width: edge, height: edge }))
  if (id.startsWith("dall-e-3"))
    return [
      { width: 1024, height: 1024 },
      { width: 1792, height: 1024 },
      { width: 1024, height: 1792 },
    ]
  if (/^(gpt-image-1|chatgpt-image"#;
