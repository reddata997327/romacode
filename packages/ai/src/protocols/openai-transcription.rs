//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/openai-transcription.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema, SchemaGetter, Stream } from "effect"
//   import { classifyProviderFailure } from "../provider-error.js"
//   import { Framing } from "../route/framing.js"
//   import { MediaProtocol } from "../route/media-protocol.js"
//   import { MediaRoute } from "../route/media.js"
//   import { AIError, mergeJsonRecords, tokenUsage, type MediaUsage } from "../schema/index.js"
//   import {
//   import { mediaTypeExtension } from "../utils/media-type.js"
//   import { ProviderShared } from "./shared.js"
//   import { MediaInput } from "./utils/media-input.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DEFAULT_BASE_URL: &str = "https://api.openai.com/v1";
pub const PATH: &str = "/audio/transcriptions";
pub type OpenAITranscriptionOptions = String /* {
  readonly chunking_strategy?:
    | "auto"
    | {
        readonly type: "server_vad"
        readonly prefix_padding_ms?: number
        readonly silence_duration_ms?: number
        readonly threshold?: number
      }
  readonly include?: ReadonlyArray<"logprobs">
  readonly keywords?: ReadonlyArray<string>
  readonly known_speaker_names?: ReadonlyArray<string>
  readonly known_speaker_references?: ReadonlyArray<string>
  readonly temperature?: number
} & Record<string, unknown> */; // original: type OpenAITranscriptionOptions = {
  readonly chunking_strategy?:
    | "auto"
    | {
        readonly type: "server_vad"
        readonly prefix_padding_ms?: number
        readonly silence_duration_ms?: number
        readonly threshold?: number
      }
  readonly include?: ReadonlyArray<"logprobs">
  readonly keywords?: ReadonlyArray<string>
  readonly known_speaker_names?: ReadonlyArray<string>
  readonly known_speaker_references?: ReadonlyArray<string>
  readonly temperature?: number
} & Record<string, unknown>
pub type Request = String /* TranscriptionRequest<TranscriptionModel<OpenAITranscriptionOptions>> */; // original: type Request = TranscriptionRequest<TranscriptionModel<OpenAITranscriptionOptions>>
pub const protocol_SOURCE: &str = r#"MediaProtocol.stream<Request, TranscriptionEvent, Frame, State>(route, {
  unsupported: ["speakers"],
  body: { from: fromRequest },
  frames: (bytes, context) =>
    streamsEvents(context.request)
      ? Framing.sse.frame(bytes)
      : Framing.document.frame(bytes).pipe(Stream.map((document) => ({ document }))),
  initial: () => ({ segments: [] }),
  step,
  finish,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const model_SOURCE: &str = r#"(input: MediaRoute.ModelInput) =>
  TranscriptionModel.fromRoute<OpenAITranscriptionOptions, Frame, State>(
    { protocol, baseURL: DEFAULT_BASE_URL, path: PATH },
    input,
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const OpenAITranscription_SOURCE: &str = r#"{
  protocol,
  model,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const route = MediaProtocol.identity({ id: "openai-transcription", name: "OpenAI Transcription", provider: "openai" })
// ---------------------------------------------------------------------------
// 1. Public model input
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 3. Streaming event schema
// ---------------------------------------------------------------------------

const Segment = Schema.Struct({
  text: Schema.String,
  start: Schema.Number,
  end: Schema.Number,
  speaker: Schema.optional(Schema.String),
})

const Usage = Schema.Union([
  Schema.Struct({
    type: Schema.Literal("tokens"),
    input_tokens: Schema.optional(Schema.Number),
    output_tokens: Schema.optional(Schema.Number),
    total_tokens: Schema.optional(Schema.Number),
    input_token_details: Schema.optional(
      Schema.Struct({ audio_tokens: Schema.optional(Schema.Number), text_tokens: Schema.optional(Schema.Number) }),
    ),
  }),
  Schema.Struct({ type: Schema.Literal("duration"), seconds: Schema.Number }),
])

const transcriptFields = {
  text: Schema.String,
  language: Schema.optional(Schema.String),
  languages: Schema.optional(Schema.Array(Schema.Struct({ code: Schema.String }))),
  duration: Schema.optional(Schema.Number),
  segments: Schema.optional(Schema.Array(Segment)),
  words: Schema.optional(
    Schema.Array(Schema.Struct({ word: Schema.String, start: Schema.Number, end: Schema.Number })),
  ),
  usage: Schema.optional(Usage),
}

const EVENT_TYPES = new Set(["transcript.text.delta", "transcript.text.segment", "transcript.text.done", "error"])
/** OpenAI may add stream event types; frames outside `EVENT_TYPES` are ignored, while a malformed known type still fails decoding. */
const UnknownEvent = Schema.Struct({
  type: Schema.String.check(Schema.makeFilter((type) => !EVENT_TYPES.has(type))),
}).pipe(
  Schema.decodeTo(Schema.Struct({ type: Schema.Literal("unknown"), rawType: Schema.String }), {
    decode: SchemaGetter.transform((event) => ({ type: "unknown" as const, rawType: event.type })),
    encode: SchemaGetter.forbidden(() => "Unknown OpenAI Transcription stream events are decode-only"),
  }),
)
const Event = Schema.Union([
  Schema.Struct({ type: Schema.Literal("transcript.text.delta"), delta: Schema.String }),
  Schema.Struct({ type: Schema.Literal("transcript.text.segment"), ...Segment.fields }),
  Schema.Struct({ type: Schema.Literal("transcript.text.done"), ...transcriptFields }),
  Schema.Struct({
    type: Schema.Literal("error"),
    message: Schema.optional(Schema.String),
    error: Schema.optional(Schema.Struct({ message: Schema.optional(Schema.String) })),
  }),
  UnknownEvent,
])
const Transcript = Schema.Struct(transcriptFields)
type Transcript = Schema.Schema.Type<typeof Transcript>

const decodeEvent = route.decodeFrame(Event)
const decodeTranscript = route.decodeFrame(Transcript)

type Frame = string | { readonly document: string }

// ---------------------------------------------------------------------------
// 4. Parser state
// ---------------------------------------------------------------------------

interface State {
  readonly segments: Array<TranscriptionSegment>
  readonly transcript?: Transcript
}

// ---------------------------------------------------------------------------
// 5. Request body construction
// ---------------------------------------------------------------------------

interface Capabilities {
  readonly stream: boolean
  readonly timestamps: ReadonlyArray<"segment" | "word">
  readonly diarize: boolean
  readonly languageField: "language" | "languages"
}

const TRANSCRIBE: Capabilities = { stream: true, timestamps: [], diarize: false, languageField: "language" }

const capabilities = (model: string): Capabilities => {
  if (model.startsWith("whisper")) return { ...TRANSCRIBE, stream: false, timestamps: ["segment", "word"] }
  if (model.includes("diarize")) return { ...TRANSCRIBE, timestamps: ["segment"], diarize: true }
  // `gpt-transcribe` replaces `language` with `languages[]` and rejects both together.
  if (model.startsWith("gpt-transcribe")) return { ...TRANSCRIBE, languageField: "languages" }
  return TRANSCRIBE
}

/** whisper-1 ignores `stream`, so its `stream` mode sends a plain request and emits only `finish`. */
const streamsEvents = (request: MediaProtocol.Addressed<Request>) =>
  request.mode === "stream" && capabilities(request.model.id).stream

const validate = (request: MediaProtocol.Addressed<Request>, model: Capabilities) => {
  const id = request.model.id
  if (request.diarize === true && !model.diarize)
    return Effect.fail(route.unsupported("media.diarize", `${id} does not diarize; use gpt-4o-transcribe-diarize`))
  if (request.prompt !== undefined && model.diarize)
    return Effect.fail(route.unsupported("media.prompt", `${id} does not accept a prompt`))
  if (
    request.timestamps === undefined ||
    request.timestamps === "none" ||
    model.timestamps.includes(request.timestamps)
  )
    return Effect.void
  return Effect.fail(route.unsupported("media.timestamps", `${id} does not return ${request.timestamps} timestamps`))
}

const RESERVED_FORM_FIELDS = new Set([
  "file",
  "model",
  "prompt",
  "language",
  "response_format",
  "timestamp_granularities",
  "stream",
])

const fromRequest = Effect.fn("OpenAITranscription.fromRequest")(function* (request: MediaProtocol.Addressed<Request>) {
  const model = capabilities(request.model.id)
  yield* validate(request, model)
  // The API detects the audio format from the upload's filename extension.
  const extension = mediaTypeExtension(request.audio.mediaType)
  if (extension === undefined)
    return yield* ProviderShared.invalidRequest(
      `${route.name} cannot name a ${request.audio.mediaType} upload; send mp3, mp4, m4a, wav, webm, ogg, or flac audio`,
    )
  const audio = yield* MediaInput.inlineBytes(route.id, request.audio)
  const r"#;
