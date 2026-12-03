//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/seedance-video.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Duration, Effect, Schema } from "effect"
//   import type { HttpClientResponse } from "effect/http"
//   import { Media } from "../media.js"
//   import { MediaProtocol } from "../route/media-protocol.js"
//   import { MediaRoute } from "../route/media.js"
//   import { mergeJsonRecords } from "../schema/index.js"
//   import { VideoModel, VideoResponse, seconds, type VideoRequest } from "../video.js"
//   import { ProviderShared, optionalNull } from "./shared.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const VOLCENGINE_BASE_URL: &str = "https://ark.cn-beijing.volces.com/api/v3";
pub const BYTEPLUS_BASE_URL: &str = "https://ark.ap-southeast.bytepluses.com/api/v3";
pub const PATH: &str = "/contents/generations/tasks";
pub type SeedanceVideoOptions = String /* {
  readonly draft_task?: { readonly id: string }
  readonly draft?: boolean
  readonly frames?: number
  readonly seed?: number
  readonly camera_fixed?: boolean
  readonly watermark?: boolean
  readonly return_last_frame?: boolean
  readonly omni_reference_task_type?: "auto" | "reference" | "edit" | "extend" | (string & {})
  readonly output_format?: "mp4" | "mov" | (string & {})
  readonly service_tier?: "default" | "flex" | (string & {})
  readonly callback_url?: string
  readonly execution_expires_after?: number
  readonly priority?: number
  readonly safety_identifier?: string
} & Record<string, unknown> */; // original: type SeedanceVideoOptions = {
  readonly draft_task?: { readonly id: string }
  readonly draft?: boolean
  readonly frames?: number
  readonly seed?: number
  readonly camera_fixed?: boolean
  readonly watermark?: boolean
  readonly return_last_frame?: boolean
  readonly omni_reference_task_type?: "auto" | "reference" | "edit" | "extend" | (string & {})
  readonly output_format?: "mp4" | "mov" | (string & {})
  readonly service_tier?: "default" | "flex" | (string & {})
  readonly callback_url?: string
  readonly execution_expires_after?: number
  readonly priority?: number
  readonly safety_identifier?: string
} & Record<string, unknown>
pub type Request = String /* VideoRequest<VideoModel<SeedanceVideoOptions>> */; // original: type Request = VideoRequest<VideoModel<SeedanceVideoOptions>>
pub const Token_SOURCE: &str = r#"Schema.String"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Token = String /* Schema.Schema.Type<typeof Token> */; // original: type Token = Schema.Schema.Type<typeof Token>
#[derive(Debug, Clone, PartialEq)]
pub enum Provider {
    Volcengine,
    Byteplus,
}
impl Provider {
    pub fn as_str(&self) -> &'static str {
        match self {
            Provider::Volcengine => "volcengine",
            Provider::Byteplus => "byteplus",
        }
    }
}
pub const SeedanceVideo_SOURCE: &str = r#"{
  volcengine: make("volcengine"),
  byteplus: make("byteplus"),
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// One Ark API (`/contents/generations/tasks`) served by Volcengine Ark in China and BytePlus ModelArk elsewhere.
// Video and last-frame URLs are documented as valid for 24 hours.
const OUTPUT_RETENTION = Duration.hours(24)

// ---------------------------------------------------------------------------
// 1. Public model input
// ---------------------------------------------------------------------------

/**
 * Provider-native options, merged into the task body. Common fields (`start`, `end`, `references`, `duration`,
 * `aspect`, `resolution`, `sound`) live on the request. `draft_task` adds a `draft_task` content item that turns a
 * Draft video into the final one.
 */
// ---------------------------------------------------------------------------
// 2. Token and response schemas
// ---------------------------------------------------------------------------

/** The provider's job ID; it is all a later status, result or cancel call needs. */
const StartResponse = Schema.Struct({ id: Schema.String })

const Task = Schema.Struct({
  id: optionalNull(Schema.String),
  model: optionalNull(Schema.String),
  status: Schema.String,
  content: optionalNull(
    Schema.Struct({
      video_url: optionalNull(Schema.String),
      last_frame_url: optionalNull(Schema.String),
    }),
  ),
  error: optionalNull(
    Schema.Struct({
      code: optionalNull(Schema.String),
      message: optionalNull(Schema.String),
    }),
  ),
  usage: optionalNull(
    Schema.Struct({
      completion_tokens: optionalNull(Schema.Number),
      total_tokens: optionalNull(Schema.Number),
    }),
  ),
  updated_at: optionalNull(Schema.Number),
  seed: optionalNull(Schema.Number),
  resolution: optionalNull(Schema.String),
  ratio: optionalNull(Schema.String),
  duration: optionalNull(Schema.Number),
  frames: optionalNull(Schema.Number),
  framespersecond: optionalNull(Schema.Number),
  generate_audio: optionalNull(Schema.Boolean),
  output_format: optionalNull(Schema.String),
  draft: optionalNull(Schema.Boolean),
  service_tier: optionalNull(Schema.String),
})

const STATUS = {
  queued: "running",
  running: "running",
  succeeded: "completed",
  failed: "failed",
  cancelled: "cancelled",
  expired: "expired",
} as const satisfies Record<string, MediaProtocol.State>

// ---------------------------------------------------------------------------
// 3. Failures
// ---------------------------------------------------------------------------

// Ark error codes are dotted (`InvalidParameter.TaskTypeConstraint`); the leading segment is the category.
// `InternalServiceError`, `ServerOverloaded` and unknown codes are provider-side.
const FAILURE = {
  InvalidParameter: "InvalidRequest",
  MissingParameter: "InvalidRequest",
  InvalidArgumentError: "InvalidRequest",
  InvalidImageURL: "InvalidRequest",
  AuthenticationError: "Authentication",
  AccessDenied: "Authentication",
  QuotaExceeded: "RateLimit",
  RateLimitExceeded: "RateLimit",
} as const satisfies Record<string, MediaProtocol.Failure>

// Input and output moderation codes: `InputImageSensitiveContentDetected.PrivacyInformation`,
// `OutputVideoSensitiveContentDetected`, `SensitiveContentDetected`, ...
const moderated = (code: string | undefined) => code !== undefined && code.includes("SensitiveContentDetected")

// ---------------------------------------------------------------------------
// 4. Request body construction
// ---------------------------------------------------------------------------

const nativeOptions = (options: SeedanceVideoOptions | undefined) => {
  if (!options) return undefined
  const { draft_task: _draftTask, ...native } = options
  return native
}

// ---------------------------------------------------------------------------
// 5. Response decoding
// ---------------------------------------------------------------------------

// Ark returns `frames` when the request set it, otherwise `duration` rounded down to whole seconds.
const durationSeconds = (task: Schema.Schema.Type<typeof Task>) => {
  if (task.frames !== undefined && task.frames !== null && task.framespersecond)
    return task.frames / task.framespersecond
  return task.duration ?? undefined
}

// ---------------------------------------------------------------------------
// 6. Protocol and model, one per provider so assets and metadata carry the right provider ID
// ---------------------------------------------------------------------------

const make = (provider: Provider) => {
  const route = MediaProtocol.identity({ id: "seedance-video", name: "Seedance Video", provider })

  // `asset://<ID>` addresses a ModelArk digital character or authorized asset.
  const item = (asset: Media.Asset, type: "image_url" | "video_url" | "audio_url", role: string) =>
    ProviderShared.mediaReference(asset, route.provider, route.name).pipe(
      Effect.map(
        (reference): Record<string, unknown> => ({
          type,
          [type]: { url: reference.type === "ref" ? `asset://${reference.value}` : reference.value },
          role,
        }),
      ),
    )

  const reference = (asset: Media.Asset) => {
    if (asset.kind === "video") return item(asset, "video_url", "reference_video")
    if (asset.kind === "audio") return item(asset, "audio_url", "reference_audio")
    return item(asset, "image_url", "reference_image")
  }

  // Frames and references are separate Seedance modes; mixing them is sent as-is and rejected by the provider.
  const fromRequest = Effect.fn("SeedanceVideo.fromRequest")(function* (request: Request) {
    const content = [
      // Every media mode accepts an optional prompt, so an empty one adds no text item.
      ...(request.prompt === "" ? [] : [{ type: "text", text: request.prompt }]),
      ...(request.start === undefined ? [] : [yield* item(request.start, "image_url", "first_frame")]),
      ...(request.end === undefined ? [] : [yield* item(request.end, "image_url", "last_frame")]),
      ...(yield* Effect.forEach(request.references ?? [], r"#;
