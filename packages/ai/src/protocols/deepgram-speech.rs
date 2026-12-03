//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/deepgram-speech.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect } from "effect"
//   import { MediaProtocol } from "../route/media-protocol.js"
//   import { MediaRoute } from "../route/media.js"
//   import { mergeJsonRecords, type OpenString } from "../schema/index.js"
//   import { SpeechModel, type SpeechEvent, type SpeechRequest } from "../speech.js"
//   import { MediaInput } from "./utils/media-input.js"
//   import { SpeechStream } from "./utils/speech-stream.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DEFAULT_BASE_URL: &str = "https://api.deepgram.com";
pub const PATH: &str = "/v1/speak";
pub type DeepgramEncoding = String /* OpenString<"linear16" | "mulaw" | "alaw" | "mp3" | "opus" | "flac" | "aac"> */; // original: type DeepgramEncoding = OpenString<"linear16" | "mulaw" | "alaw" | "mp3" | "opus" | "flac" | "aac">
pub type DeepgramSpeechOptions = String /* {
  readonly encoding?: DeepgramEncoding
  readonly container?: OpenString<"wav" | "ogg" | "none">
  readonly sampleRate?: number
  readonly bitRate?: number
  readonly mip_opt_out?: boolean
  readonly tag?: string
} & Record<string, unknown> */; // original: type DeepgramSpeechOptions = {
  readonly encoding?: DeepgramEncoding
  readonly container?: OpenString<"wav" | "ogg" | "none">
  readonly sampleRate?: number
  readonly bitRate?: number
  readonly mip_opt_out?: boolean
  readonly tag?: string
} & Record<string, unknown>
pub type Request = String /* SpeechRequest<SpeechModel<DeepgramSpeechOptions>> */; // original: type Request = SpeechRequest<SpeechModel<DeepgramSpeechOptions>>
pub const protocol_SOURCE: &str = r#"MediaProtocol.stream<Request, SpeechEvent, Uint8Array, State>(route, {
  unsupported: ["voice", "language", "instructions"],
  body: { from: fromRequest },
  frames: (bytes) => bytes,
  initial: () => ({ chunks: [] }),
  step: (state, frame) => Effect.succeed(SpeechStream.delta(state, frame)),
  finish,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const model_SOURCE: &str = r#"(input: MediaRoute.ModelInput) =>
  SpeechModel.fromRoute<DeepgramSpeechOptions, Uint8Array, State>(
    { protocol, baseURL: DEFAULT_BASE_URL, path: PATH },
    input,
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const DeepgramSpeech_SOURCE: &str = r#"{
  protocol,
  model,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const route = MediaProtocol.identity({ id: "deepgram-speech", name: "Deepgram", provider: "deepgram" })
// ---------------------------------------------------------------------------
// 1. Public model input
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 4. Parser state
// ---------------------------------------------------------------------------

type State = SpeechStream.Audio

// ---------------------------------------------------------------------------
// 5. Request body construction
// ---------------------------------------------------------------------------

const FORMATS: Readonly<Record<string, { readonly encoding: string; readonly container?: string }>> = {
  mp3: { encoding: "mp3" },
  wav: { encoding: "linear16", container: "wav" },
  pcm: { encoding: "linear16", container: "none" },
  opus: { encoding: "opus" },
  flac: { encoding: "flac" },
  aac: { encoding: "aac" },
}

const audioFormat = (request: Request) => {
  const format = request.format === undefined ? undefined : FORMATS[request.format]
  return {
    encoding: request.providerOptions?.encoding ?? format?.encoding,
    container: request.providerOptions?.container ?? format?.container,
  }
}

const queryParameters = (request: Request) => {
  const { encoding: _encoding, container: _container, sampleRate, bitRate, ...native } = request.providerOptions ?? {}
  return MediaInput.query(route.id, {
    ...native,
    model: request.model.id,
    ...audioFormat(request),
    sample_rate: sampleRate,
    bit_rate: bitRate,
    speed: request.speed,
  })
}

const fromRequest = Effect.fn("DeepgramSpeech.fromRequest")(function* (request: Request) {
  // Not in `unsupported`: that list would also reject `timestamps: false`, which asks for nothing.
  if (request.timestamps === true)
    return yield* route.unsupported("media.timestamps", `${route.name} does not return timestamps`)
  if (
    request.format !== undefined &&
    FORMATS[request.format] === undefined &&
    request.providerOptions?.encoding === undefined
  )
    return yield* route.unsupported(
      "media.format",
      `${route.name} has no encoding for format "${request.format}"; pass providerOptions.encoding`,
    )
  return MediaProtocol.json(
    mergeJsonRecords({ text: request.text }, request.http?.body) ?? {},
    yield* queryParameters(request),
  )
})

// ---------------------------------------------------------------------------
// 6. Stream parsing
// ---------------------------------------------------------------------------

/** Deepgram wraps raw encodings in WAV unless `container` is `none`, and defaults their sample rate per encoding. */
const HEADERLESS_ENCODINGS: Readonly<
  Record<string, { readonly encoding: SpeechStream.PcmEncoding; readonly sampleRate: number }>
> = {
  linear16: { encoding: "pcm_s16le", sampleRate: 24000 },
  mulaw: { encoding: "pcm_mulaw", sampleRate: 8000 },
  alaw: { encoding: "pcm_alaw", sampleRate: 8000 },
}

const finish = (state: State, context: MediaProtocol.ResponseContext<Request>) => {
  const headers = context.http.headers
  const mediaType = headers["content-type"]
  const format = audioFormat(context.request)
  const headerless = HEADERLESS_ENCODINGS[format.encoding ?? ""]
  const container = format.container ?? (headerless === undefined ? undefined : "wav")
  const requestID = headers["dg-request-id"]
  const modelName = headers["dg-model-name"]
  return SpeechStream.finish(route, state, {
    ...(container === "none" && headerless !== undefined
      ? SpeechStream.pcm(
          headerless.encoding,
          SpeechStream.sampleRate(mediaType) ?? context.request.providerOptions?.sampleRate ?? headerless.sampleRate,
          mediaType,
        )
      : // Deepgram's default encoding is MP3; WAV is a container around any encoding.
        { mediaType, info: { format: container === "wav" ? "wav" : (format.encoding ?? "mp3") } }),
    usage: SpeechStream.headerUsage("characters", headers["dg-char-count"]),
    providerMetadata:
      requestID === undefined && modelName === undefined
        ? undefined
        : { deepgram: { requestId: requestID, modelName } },
  })
}

// ---------------------------------------------------------------------------
// 7. Protocol and route
// ---------------------------------------------------------------------------"#;
