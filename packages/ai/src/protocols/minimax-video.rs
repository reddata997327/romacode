//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/minimax-video.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Duration, Effect, Schema } from "effect"
//   import type { HttpClientResponse } from "effect/http"
//   import { Media } from "../media.js"
//   import { MediaProtocol } from "../route/media-protocol.js"
//   import { MediaRoute } from "../route/media.js"
//   import { AIError, QuotaExceededError, mergeJsonRecords, type OpenString } from "../schema/index.js"
//   import { VideoModel, VideoResponse, seconds, type VideoRequest } from "../video.js"
//   import { ProviderShared, optionalNull } from "./shared.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DEFAULT_BASE_URL: &str = "https://api.minimax.io";
pub const PATH: &str = "/v2/video_generation";
pub const STATUS_PATH: &str = "/v2/query/video_generation";
pub const HAILUO_PATH: &str = "/v1/video_generation";
pub const HAILUO_STATUS_PATH: &str = "/v1/query/video_generation";
pub const FILE_PATH: &str = "/v1/files/retrieve";
pub type MiniMaxVideoOptions = String /* {
  readonly extra?: { readonly prompt_expansion_mode?: OpenString<"disabled" | "balanced" | "quality"> }
  readonly response_format?: OpenString<"task" | "flat">
  readonly prompt_optimizer?: boolean
  readonly fast_pretreatment?: boolean
  readonly callback_url?: string
} & Record<string, unknown> */; // original: type MiniMaxVideoOptions = {
  readonly extra?: { readonly prompt_expansion_mode?: OpenString<"disabled" | "balanced" | "quality"> }
  readonly response_format?: OpenString<"task" | "flat">
  readonly prompt_optimizer?: boolean
  readonly fast_pretreatment?: boolean
  readonly callback_url?: string
} & Record<string, unknown>
pub type Request = String /* VideoRequest<VideoModel<MiniMaxVideoOptions>> */; // original: type Request = VideoRequest<VideoModel<MiniMaxVideoOptions>>
pub const Token_SOURCE: &str = r#"Schema.String"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Token = String /* Schema.Schema.Type<typeof Token> */; // original: type Token = Schema.Schema.Type<typeof Token>
pub const protocol_SOURCE: &str = r#"MediaProtocol.queued<Request, VideoResponse, Token>(route, {
  token: Token,
  start: { body: { from: fromRequest }, decode: decodeStart },
  status: { path: (token) => `${STATUS_PATH}/${encodeURIComponent(token)}`, decode: decodeStatus },
  result: { path: (token) => `${STATUS_PATH}/${encodeURIComponent(token)}`, decode: decodeResult },
  // Cancels a queued task"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const hailuoProtocol_SOURCE: &str = r#"MediaProtocol.queued<Request, VideoResponse, Token>(hailuoRoute, {
  token: Token,
  start: { body: { from: hailuoFromRequest }, decode: decodeHailuoStart },
  status: { path: hailuoStatusPath, decode: decodeHailuoStatus },
  result: { path: hailuoStatusPath, decode: decodeHailuoResult },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const h3Model_SOURCE: &str = r#"(input: MediaRoute.ModelInput) =>
  VideoModel.fromRoute<MiniMaxVideoOptions>({ protocol, baseURL: DEFAULT_BASE_URL, path: PATH }, input)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const hailuoModel_SOURCE: &str = r#"(input: MediaRoute.ModelInput) =>
  VideoModel.fromRoute<MiniMaxVideoOptions>(
    { protocol: hailuoProtocol, baseURL: DEFAULT_BASE_URL, path: HAILUO_PATH },
    input,
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const model_SOURCE: &str = r#"(input: MediaRoute.ModelInput) => (isHailuo(input.id) ? hailuoModel(input) : h3Model(input))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MiniMaxVideo_SOURCE: &str = r#"{
  protocol,
  hailuoProtocol,
  model,
  h3Model,
  hailuoModel,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// MiniMax runs two video APIs with different bodies, statuses and results: H3 on v2 and Hailuo on v1.
const route = MediaProtocol.identity({ id: "minimax-video", name: "MiniMax Video", provider: "minimax" })
const hailuoRoute = MediaProtocol.identity({
  id: "minimax-hailuo-video",
  name: "MiniMax Hailuo Video",
  provider: "minimax",
})
/** The API host without a version: H3 is served under `/v2` and Hailuo under `/v1`. */
const DOWNLOAD_RETENTION = Duration.hours(1)

// ---------------------------------------------------------------------------
// 1. Public model input
// ---------------------------------------------------------------------------

/**
 * Provider-native options, merged into the body. Common fields (`start`, `end`, `references`, `duration`, `aspect`,
 * `resolution`, `sound`) live on the request. `extra` and `response_format` are H3 (v2) fields; `prompt_optimizer`
 * and `fast_pretreatment` are Hailuo (v1) fields; both APIs take `callback_url`.
 */
// ---------------------------------------------------------------------------
// 2. Token and response schemas
// ---------------------------------------------------------------------------

/** The provider's job ID; it is all a later status, result or cancel call needs. */
const BaseResp = optionalNull(
  Schema.Struct({
    status_code: Schema.Number,
    status_msg: optionalNull(Schema.String),
  }),
)

const StartResponse = Schema.Struct({ task_id: Schema.String })

const Task = Schema.Struct({
  id: optionalNull(Schema.String),
  model: optionalNull(Schema.String),
  status: optionalNull(Schema.String),
  error: optionalNull(
    Schema.Struct({
      code: optionalNull(Schema.Union([Schema.String, Schema.Number])),
      message: optionalNull(Schema.String),
    }),
  ),
  content: optionalNull(Schema.Struct({ url: optionalNull(Schema.String) })),
  resolution: optionalNull(Schema.String),
  duration: optionalNull(Schema.Number),
  ratio: optionalNull(Schema.String),
  usage: optionalNull(Schema.Record(Schema.String, Schema.Unknown)),
})

// `response_format: "flat"` moves the task fields from `task` to the top level.
const TaskResponse = Schema.Struct({ ...Task.fields, task: optionalNull(Task) })

const HailuoStartResponse = Schema.Struct({ task_id: optionalNull(Schema.String), base_resp: BaseResp })

const HailuoTask = Schema.Struct({
  status: optionalNull(Schema.String),
  file_id: optionalNull(Schema.String),
  video_width: optionalNull(Schema.Number),
  video_height: optionalNull(Schema.Number),
  base_resp: BaseResp,
})

const HailuoFile = Schema.Struct({
  file: optionalNull(
    Schema.Struct({
      download_url: optionalNull(Schema.String),
    }),
  ),
  base_resp: BaseResp,
})

const STATUS = {
  queued: "running",
  running: "running",
  succeeded: "completed",
  failed: "failed",
  cancelled: "cancelled",
} as const satisfies Record<string, MediaProtocol.State>

const HAILUO_STATUS = {
  Preparing: "running",
  Queueing: "running",
  Processing: "running",
  Success: "completed",
  Fail: "failed",
} as const satisfies Record<string, MediaProtocol.State>

// ---------------------------------------------------------------------------
// 3. Failures
// ---------------------------------------------------------------------------

// Error codes from https://platform.minimax.io/docs/api-reference/errorcode; unknown codes are provider-side.
const FAILURE: Readonly<Record<string, MediaProtocol.Failure>> = {
  1002: "RateLimit",
  1004: "Authentication",
  1039: "RateLimit",
  2013: "InvalidRequest",
  2049: "Authentication",
}
const INSUFFICIENT_BALANCE = 1008
// 1026 flags the input and 1027 the generated video.
const CONTENT_POLICY = new Set(["1026", "1027"])

type Output = Effect.Success<ReturnType<typeof route.text>>

const failed = (output: Output, name: string, code: string | number | undefined, detail: string | undefined) => {
  const message = `${name} generation failed${code === undefined ? "" : ` (${code})`}${detail === undefined ? "" : `: ${detail}`}`
  if (code !== undefined && CONTENT_POLICY.has(String(code))) return output.contentPolicy(message)
  if (code !== undefined && Number(code) === INSUFFICIENT_BALANCE)
    return new AIError({ reason: new QuotaExceededError({ message, body: output.body, http: output.http }) })
  return output.ended("failed", message, MediaProtocol.failure(FAILURE, code))
}

// v1 answers errors with HTTP 200 and a non-zero `base_resp.status_code`.
const baseError = (
  output: Output,
  base: { readonly status_code: number; readonly status_msg?: string | null } | null | undefined,
) =>
  base === undefined || base === null || base.status_code === 0
    ? undefined
    : failed(output, hailuoRoute.name, base.status_code, base.status_msg ?? undefined)

// ---------------------------------------------------------------------------
// 5. Request body construction
// ---------------------------------------------------------------------------

/** H3 takes URLs, data URIs and `mm_file://{file_id}` references to MiniMax files. */
const mediaUrl = (asset: Media.Asset) =>
  ProviderShared.mediaReference(asset, route.provider, route.name).pipe(
    Effect.map((reference) => (reference.type === "ref" ? `mm_file://${reference.value}` : reference.value)),
  )

const ROLES = { image: "reference_image", video: "reference_video", audio: "reference_audio" } as const

const item = (asset: Media.Asset, role: string) =>
  mediaUrl(asset).pipe(
    Effect.map((url) => {
      const type = asset.kind === "video" ? "video_url" : asset.kind === "audio" ? "audio_url" : "image_url"
      return { type, [type]: { url }, role }
    }),
  )

const reference = (asset: Media.Asset) =>
  item(asset, asset.kind === "video" || asset.kind === "audio" ? ROLES[asset.kind] : ROLES.image)

/** MiniMax spells resolutions in uppercase (`480P`, `768P`, `2K`). */
const resolution = (request: Request) => request.resolution?.toUpperCase()

const fromRequest = Effect.fn("MiniMaxVideo.fromRequest")(function* (reques"#;
