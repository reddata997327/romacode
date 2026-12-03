//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/openrouter-video.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import type { HttpClientResponse } from "effect/http"
//   import { Media } from "../media.js"
//   import { MediaProtocol } from "../route/media-protocol.js"
//   import { MediaRoute } from "../route/media.js"
//   import { mergeJsonRecords } from "../schema/index.js"
//   import { VideoModel, VideoResponse, seconds, type VideoRequest } from "../video.js"
//   import { ProviderShared, optionalNull } from "./shared.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DEFAULT_BASE_URL: &str = "https://openrouter.ai/api/v1";
pub const PATH: &str = "/videos";
pub type OpenRouterVideoOptions = String /* {
  readonly provider?: {
    readonly order?: ReadonlyArray<string>
    readonly only?: ReadonlyArray<string>
    readonly ignore?: ReadonlyArray<string>
    readonly options?: Readonly<Record<string, Record<string, unknown>>>
  } & Record<string, unknown>
  readonly previous_job_id?: string
  readonly seed?: number
  readonly size?: string
  readonly callback_url?: string
  readonly user?: string
  readonly session_id?: string
} & Record<string, unknown> */; // original: type OpenRouterVideoOptions = {
  readonly provider?: {
    readonly order?: ReadonlyArray<string>
    readonly only?: ReadonlyArray<string>
    readonly ignore?: ReadonlyArray<string>
    readonly options?: Readonly<Record<string, Record<string, unknown>>>
  } & Record<string, unknown>
  readonly previous_job_id?: string
  readonly seed?: number
  readonly size?: string
  readonly callback_url?: string
  readonly user?: string
  readonly session_id?: string
} & Record<string, unknown>
pub type Request = String /* VideoRequest<VideoModel<OpenRouterVideoOptions>> */; // original: type Request = VideoRequest<VideoModel<OpenRouterVideoOptions>>
pub const Token_SOURCE: &str = r#"Schema.String"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Token = String /* Schema.Schema.Type<typeof Token> */; // original: type Token = Schema.Schema.Type<typeof Token>
pub const protocol_SOURCE: &str = r#"MediaProtocol.queued<Request, VideoResponse, Token>(route, {
  token: Token,
  start: { body: { from: fromRequest }, decode: decodeStart },
  status: { path: jobPath, decode: decodeStatus },
  result: { path: jobPath, decode: decodeResult },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const model_SOURCE: &str = r#"(input: MediaRoute.ModelInput) =>
  VideoModel.fromRoute<OpenRouterVideoOptions>({ protocol, baseURL: DEFAULT_BASE_URL, path: PATH }, input)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const OpenRouterVideo_SOURCE: &str = r#"{
  protocol,
  model,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const route = MediaProtocol.identity({ id: "openrouter-video", name: "OpenRouter Video", provider: "openrouter" })
// ---------------------------------------------------------------------------
// 1. Public model input
// ---------------------------------------------------------------------------

/**
 * Provider-native options. Common fields (`start`, `end`, `references`, `duration`, `aspect`, `resolution`, `sound`)
 * live on the request. `provider` routes the request and forwards the upstream provider's own parameters under
 * `provider.options.<slug>` (see each model's `allowed_passthrough_parameters`); `previous_job_id` edits or extends a
 * finished OpenRouter job on the same model.
 */
// ---------------------------------------------------------------------------
// 2. Token and response schemas
// ---------------------------------------------------------------------------

/** The provider's job ID; it is all a later status, result or cancel call needs. */
const StartResponse = Schema.Struct({ id: Schema.String, status: optionalNull(Schema.String) })

const Job = Schema.Struct({
  id: optionalNull(Schema.String),
  generation_id: optionalNull(Schema.String),
  status: Schema.String,
  unsigned_urls: optionalNull(Schema.Array(Schema.String)),
  expires_at: optionalNull(Schema.Number),
  error: optionalNull(Schema.String),
  usage: optionalNull(
    Schema.Struct({
      cost: optionalNull(Schema.Number),
      is_byok: optionalNull(Schema.Boolean),
    }),
  ),
})

// ---------------------------------------------------------------------------
// 3. Status
// ---------------------------------------------------------------------------

const STATUS = {
  pending: "running",
  in_progress: "running",
  completed: "completed",
  failed: "failed",
  cancelled: "cancelled",
  expired: "expired",
} as const satisfies Record<string, MediaProtocol.State>

// ---------------------------------------------------------------------------
// 4. Body construction
// ---------------------------------------------------------------------------

const imagePart = (asset: Media.Asset) =>
  ProviderShared.mediaReference(asset, undefined, route.name).pipe(
    Effect.map((reference) => ({ type: "image_url", image_url: { url: reference.value } })),
  )

const referencePart = Effect.fn("OpenRouterVideo.referencePart")(function* (asset: Media.Asset) {
  // OpenRouter rejects inline video and audio ("Only HTTPS URLs are allowed", verified live); inline images work.
  if ((asset.kind === "video" || asset.kind === "audio") && asset.source.type !== "url")
    return yield* route.unsupported(
      "video.references",
      `${route.name} only takes reference ${asset.kind} as http(s) URLs`,
    )
  const reference = yield* ProviderShared.mediaReference(asset, undefined, route.name)
  if (asset.kind === "video") return { type: "video_url", video_url: { url: reference.value } }
  if (asset.kind === "audio") return { type: "audio_url", audio_url: { url: reference.value } }
  return { type: "image_url", image_url: { url: reference.value } }
})

const fromRequest = Effect.fn("OpenRouterVideo.fromRequest")(function* (request: Request) {
  const frames = [
    ...(request.start === undefined
      ? []
      : [{ ...(yield* imagePart(request.start)), frame_type: "first_frame" as const }]),
    ...(request.end === undefined ? [] : [{ ...(yield* imagePart(request.end)), frame_type: "last_frame" as const }]),
  ]
  const inputReferences = yield* Effect.forEach(request.references ?? [], referencePart)
  return MediaProtocol.json(
    mergeJsonRecords(
      {
        model: request.model.id,
        prompt: request.prompt,
        frame_images: frames.length === 0 ? undefined : frames,
        input_references: inputReferences.length === 0 ? undefined : inputReferences,
        duration: request.duration === undefined ? undefined : seconds(request.duration),
        // Leaving the aspect ratio out is how OpenRouter follows the input image on models that can.
        aspect_ratio: request.aspect === "auto" ? undefined : request.aspect,
        resolution: request.resolution === undefined ? undefined : resolution(request.resolution),
        generate_audio: request.sound,
      },
      request.providerOptions,
      request.http?.body,
    ) ?? {},
  )
})

// OpenRouter spells the K resolutions in upper case (`1K`, `2K`, `4K`).
const resolution = (value: string) => (/^\dk$/.test(value) ? value.toUpperCase() : value)

// ---------------------------------------------------------------------------
// 5. Response decoding
// ---------------------------------------------------------------------------

const decodeStart = route.decodeStarted(StartResponse, (value) => ({
  token: value.id,
  snapshot: { id: value.id, ...MediaProtocol.status(STATUS, value.status ?? "pending") },
}))

const decodeJob = route.decodeJson(Job)

const decodeStatus = Effect.fn("OpenRouterVideo.decodeStatus")(function* (
  response: HttpClientResponse.HttpClientResponse,
  context: MediaProtocol.PollContext<Token>,
) {
  const output = yield* decodeJob(response)
  return { id: context.token, ...MediaProtocol.status(STATUS, output.value.status) }
})

const decodeResult = Effect.fn("OpenRouterVideo.decodeResult")(function* (
  response: HttpClientResponse.HttpClientResponse,
  context: MediaProtocol.PollContext<Token>,
) {
  const output = yield* decodeJob(response)
  const job = output.value
  const status = MediaProtocol.state(STATUS, job.status)
  if (status === "running") return yield* output.pending(context.token)
  if (status === "failed") {
    const message = `${route.name} generation failed${job.error ? `: ${job.error}` : ""}`
    if (job.error && /content policy|moderat/i.test(job.error)) return yield* output.contentPolicy(message)
    return yield* output.ended("failed", message)
  }
  if (status !== "completed")
    return yield* output.ended(
      status,
      `${route.name} job ${context.token} ${status}${job.error ? `: ${job.error}` : ""}`"#;
