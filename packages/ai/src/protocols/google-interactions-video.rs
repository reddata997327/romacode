//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/google-interactions-video.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import type { HttpClientResponse } from "effect/http"
//   import { Media } from "../media.js"
//   import { MediaProtocol } from "../route/media-protocol.js"
//   import { MediaRoute } from "../route/media.js"
//   import { mergeJsonRecords, tokenUsage, type OpenString } from "../schema/index.js"
//   import { VideoModel, VideoResponse, seconds, type VideoRequest } from "../video.js"
//   import { GoogleInteractions } from "./google-interactions.js"
//   import { optionalNull } from "./shared.js"
//   import { GeminiGenerateContent } from "./utils/gemini-generate-content.js"
//   import { MediaInput } from "./utils/media-input.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DEFAULT_BASE_URL_SOURCE: &str = r#"GoogleInteractions.DEFAULT_BASE_URL"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const PATH: &str = "/interactions";
pub type GoogleVideoOptions = String /* {
  readonly previous_interaction_id?: string
  readonly generation_config?: {
    readonly video_config?: {
      readonly task?: OpenString<"text_to_video" | "image_to_video" | "reference_to_video" | "edit" | "extend">
    } & Record<string, unknown>
  } & Record<string, unknown>
  readonly response_format?: { readonly delivery?: OpenString<"inline" | "uri"> } & Record<string, unknown>
  readonly service_tier?: OpenString<"flex" | "standard" | "priority">
  readonly webhook_config?: {
    readonly uris?: ReadonlyArray<string>
    readonly user_metadata?: Record<string, unknown>
  }
} & Record<string, unknown> */; // original: type GoogleVideoOptions = {
  readonly previous_interaction_id?: string
  readonly generation_config?: {
    readonly video_config?: {
      readonly task?: OpenString<"text_to_video" | "image_to_video" | "reference_to_video" | "edit" | "extend">
    } & Record<string, unknown>
  } & Record<string, unknown>
  readonly response_format?: { readonly delivery?: OpenString<"inline" | "uri"> } & Record<string, unknown>
  readonly service_tier?: OpenString<"flex" | "standard" | "priority">
  readonly webhook_config?: {
    readonly uris?: ReadonlyArray<string>
    readonly user_metadata?: Record<string, unknown>
  }
} & Record<string, unknown>
pub type Request = String /* VideoRequest<VideoModel<GoogleVideoOptions>> */; // original: type Request = VideoRequest<VideoModel<GoogleVideoOptions>>
pub const Token_SOURCE: &str = r#"Schema.String"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Token = String /* Schema.Schema.Type<typeof Token> */; // original: type Token = Schema.Schema.Type<typeof Token>
pub const protocol_SOURCE: &str = r#"MediaProtocol.queued<Request, VideoResponse, Token>(route, {
  token: Token,
  start: { body: { from: fromRequest }, decode: decodeStart },
  status: { path: interactionPath, decode: decodeStatus },
  result: { path: interactionPath, decode: decodeResult },
  cancel: { method: "POST", path: (token) => `${interactionPath(token)}/cancel` },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const model_SOURCE: &str = r#"(input: MediaRoute.ModelInput) =>
  VideoModel.fromRoute<GoogleVideoOptions>({ protocol, baseURL: DEFAULT_BASE_URL, path: PATH }, input)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const GoogleInteractionsVideo_SOURCE: &str = r#"{
  protocol,
  model,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const route = MediaProtocol.identity({
  id: "google-interactions-video",
  name: "Google Interactions Video",
  provider: "google",
})
// ---------------------------------------------------------------------------
// 1. Public model input
// ---------------------------------------------------------------------------

/**
 * Provider-native Interactions fields, merged into the body. Common fields (`start`, `end`, `references`,
 * `duration`, `aspect`, `resolution`) live on the request. Edit or extend a video by passing it as a reference with
 * `generation_config.video_config.task`, or continue a generated one with `previous_interaction_id`.
 */
// ---------------------------------------------------------------------------
// 2. Token and response schemas
// ---------------------------------------------------------------------------

/** The provider's job ID; it is all a later status, result or cancel call needs. */
const Content = Schema.Struct({
  type: Schema.String,
  data: optionalNull(Schema.String),
  uri: optionalNull(Schema.String),
  mime_type: optionalNull(Schema.String),
  text: optionalNull(Schema.String),
})

const Usage = Schema.StructWithRest(
  Schema.Struct({
    total_input_tokens: optionalNull(Schema.Number),
    total_output_tokens: optionalNull(Schema.Number),
    total_thought_tokens: optionalNull(Schema.Number),
    total_tokens: optionalNull(Schema.Number),
  }),
  [Schema.Record(Schema.String, Schema.Unknown)],
)

const Interaction = Schema.Struct({
  id: Schema.String,
  status: Schema.String,
  model: optionalNull(Schema.String),
  steps: optionalNull(
    Schema.Array(Schema.Struct({ type: Schema.String, content: optionalNull(Schema.Array(Content)) })),
  ),
  usage: optionalNull(Usage),
  errors: optionalNull(
    Schema.Array(Schema.Struct({ code: optionalNull(Schema.String), message: optionalNull(Schema.String) })),
  ),
})

// `incomplete` is terminal ("completed, but contains incomplete results"); the result read decides whether a video
// came back. `requires_action` and `requires_continuation` are not documented for video and stay running.
const STATUS = {
  in_progress: "running",
  completed: "completed",
  incomplete: "completed",
  failed: "failed",
  cancelled: "cancelled",
} as const satisfies Record<string, MediaProtocol.State>

// ---------------------------------------------------------------------------
// 3. Failures
// ---------------------------------------------------------------------------

// Interaction error codes are documented only as "a URI that identifies the error type"; the last segment carries the
// canonical Google status name.
const FAILURE = {
  INVALID_ARGUMENT: "InvalidRequest",
  FAILED_PRECONDITION: "InvalidRequest",
  OUT_OF_RANGE: "InvalidRequest",
  PERMISSION_DENIED: "Authentication",
  UNAUTHENTICATED: "Authentication",
  RESOURCE_EXHAUSTED: "RateLimit",
} as const satisfies Record<string, MediaProtocol.Failure>

const errorCode = (code: string | null | undefined) =>
  code?.split("/").at(-1)?.trim().toUpperCase().replaceAll("-", "_") || undefined

// ---------------------------------------------------------------------------
// 5. Request body construction
// ---------------------------------------------------------------------------

// Omni has no role field for media: it reads one image as the start frame and two as start and end. The task hint
// pins that reading when only frames, or only references, are sent; with both, the prompt decides.
const task = (request: Request) => {
  const frames = request.start !== undefined || request.end !== undefined
  const references = (request.references ?? []).length > 0
  if (frames && !references) return "image_to_video"
  if (references && !frames) return "reference_to_video"
  return undefined
}

const fromRequest = Effect.fn("GoogleInteractionsVideo.fromRequest")(function* (request: Request) {
  if (request.end !== undefined && request.start === undefined)
    return yield* route.unsupported("video.end", `${route.name} reads a lone image as the start frame; send start too`)
  const media = yield* Effect.forEach(
    [request.start, request.end, ...(request.references ?? [])].filter(
      (asset): asset is Media.Asset => asset !== undefined,
    ),
    GoogleInteractions.mediaContent,
  )
  const responseFormat = {
    // `auto` follows the input image, which Omni expresses by leaving the ratio out.
    aspect_ratio: request.aspect === "auto" ? undefined : request.aspect,
    resolution: request.resolution?.toLowerCase(),
    duration: request.duration === undefined ? undefined : `${seconds(request.duration)}s`,
  }
  const videoTask = task(request)
  return MediaProtocol.json(
    mergeJsonRecords(
      {
        model: request.model.id,
        input: [...media, { type: "text", text: request.prompt }],
        background: true,
        response_format: Object.values(responseFormat).some((value) => value !== undefined)
          ? { type: "video", ...responseFormat }
          : undefined,
        generation_config: videoTask === undefined ? undefined : { video_config: { task: videoTask } },
      },
      request.providerOptions,
      request.http?.body,
    ) ?? {},
  )
})

// ---------------------------------------------------------------------------
// 6. Response decoding
// ---------------------------------------------------------------------------

const decodeStart = route.decodeStarted(Interaction, (value) => ({
  token: value.id,
  snapshot: { id: value.id, ...MediaProtocol.status(STATUS, value.status) },
}))

const decodeInteraction = route.decodeJson(Interaction)

const decodeStatus = Effect.fn("GoogleInteractionsVideo.decodeStatus")(function* (
  response: HttpClientResponse.HttpClientResponse,
  context: MediaProtocol.PollContext<Token>,
) {
  const output = yield* decodeInteraction(response)
  return { id: context.token, ...MediaProtocol.status(STATUS, output.value.status) }
})

const decodeResult = Effect.fn("GoogleInteractionsVideo.decodeResult")"#;
