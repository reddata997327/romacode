//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/transcription.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema, Stream } from "effect"
//   import { Generation, ProgressEvent, type AwaitOptions } from "./generation.js"
//   import { Media } from "./media.js"
//   import { MediaModel, composeRoute, tryRequest } from "./media-model.js"
//   import { MediaRoute } from "./route/media.js"
//   import { AIError, MediaUsage, ProviderMetadata, ProviderOptions, type BaseRequest } from "./schema/index.js"
//   import { AI } from "./ai.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type TranscriptionOptions = String /* MediaModel.Options */; // original: type TranscriptionOptions = MediaModel.Options
pub type TranscriptionRoute = String /* MediaRoute.AnyRoute<TranscriptionRequest, TranscriptionEvent, TranscriptionResponse> */; // original: type TranscriptionRoute = MediaRoute.AnyRoute<TranscriptionRequest, TranscriptionEvent, TranscriptionResponse>
#[derive(Debug, Clone, Default)]
pub struct TranscriptionModel {
}

impl TranscriptionModel {
}
pub const TranscriptionModelSchema_SOURCE: &str = r#"Schema.declare(
  (value): value is TranscriptionModel => value instanceof TranscriptionModel,
  { expected: "Transcription.Model" },
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const TranscriptionTimestamps_SOURCE: &str = r#"Schema.Literals(["none", "segment", "word"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type TranscriptionTimestamps = String /* Schema.Schema.Type<typeof TranscriptionTimestamps> */; // original: type TranscriptionTimestamps = Schema.Schema.Type<typeof TranscriptionTimestamps>
pub type TranscriptionRequest = String /* TranscriptionModel> = Omit<
  typeof TranscriptionRequestSchema.Type,
  "model" | "providerOptions"
> &
  BaseRequest<Model, TranscriptionModelOptions<Model>> */; // original: type TranscriptionRequest = TranscriptionModel> = Omit<
  typeof TranscriptionRequestSchema.Type,
  "model" | "providerOptions"
> &
  BaseRequest<Model, TranscriptionModelOptions<Model>>
pub type TranscriptionModelOptions = String /* Model extends TranscriptionModel<infer Options> ? Options : never */; // original: type TranscriptionModelOptions = Model extends TranscriptionModel<infer Options> ? Options : never
pub type TranscriptionRequestInput = String /* TranscriptionModel> = Omit<
  TranscriptionRequest<Model>,
  "providerOptions"
> & {
  readonly providerOptions?: NoInfer<TranscriptionModelOptions<Model>>
} */; // original: type TranscriptionRequestInput = TranscriptionModel> = Omit<
  TranscriptionRequest<Model>,
  "providerOptions"
> & {
  readonly providerOptions?: NoInfer<TranscriptionModelOptions<Model>>
}
pub const TranscriptionSegment_SOURCE: &str = r#"Schema.Struct({
  text: Schema.String,
  startSeconds: Schema.Number,
  endSeconds: Schema.Number,
  speaker: Schema.optional(Schema.String),
}).annotate({ identifier: "Transcription.Segment" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type TranscriptionSegment = String /* Schema.Schema.Type<typeof TranscriptionSegment> */; // original: type TranscriptionSegment = Schema.Schema.Type<typeof TranscriptionSegment>
pub const TranscriptionWord_SOURCE: &str = r#"Schema.Struct({
  text: Schema.String,
  startSeconds: Schema.Number,
  endSeconds: Schema.Number,
  speaker: Schema.optional(Schema.String),
  confidence: Schema.optional(Schema.Number),
}).annotate({ identifier: "Transcription.Word" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type TranscriptionWord = String /* Schema.Schema.Type<typeof TranscriptionWord> */; // original: type TranscriptionWord = Schema.Schema.Type<typeof TranscriptionWord>
#[derive(Debug, Clone, Default)]
pub struct TranscriptionResponse {
}

impl TranscriptionResponse {
}
pub const TranscriptionTextDeltaEvent_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("text-delta"),
  delta: Schema.String,
}).annotate({ identifier: "Transcription.Event.TextDelta" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const TranscriptionSegmentEvent_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("segment"),
  segment: TranscriptionSegment,
}).annotate({ identifier: "Transcription.Event.Segment" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const TranscriptionFinishEvent_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("finish"),
  ...transcriptFields,
}).annotate({ identifier: "Transcription.Event.Finish" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const TranscriptionEvent_SOURCE: &str = r#"Schema.Union([
  ProgressEvent,
  TranscriptionTextDeltaEvent,
  TranscriptionSegmentEvent,
  TranscriptionFinishEvent,
]).pipe(Schema.toTaggedUnion("type"))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type TranscriptionEvent = String /* Schema.Schema.Type<typeof TranscriptionEvent> */; // original: type TranscriptionEvent = Schema.Schema.Type<typeof TranscriptionEvent>
pub const request_SOURCE: &str = r#"<const Model extends TranscriptionModel>(
  input: TranscriptionRequestInput<Model>,
): TranscriptionRequest<Model> => ({
  ...input,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns Effect.Effect<TranscriptionResponse, AIError, AI.Service>
export function generate(input: TranscriptionRequestInput, options?: AwaitOptions)).
pub fn generate(_input: String /* TranscriptionRequestInput<Model> */, _options: AwaitOptions) {
    // return requestEffect(input).pipe(
    //     Effect.flatMap((request) => AI.Service.use((ai) => ai.transcription.generate(request, options))),
    //   )
}
pub fn generate(_input: TranscriptionRequestInput, _options: AwaitOptions) {
    // return requestEffect(input).pipe(
    //     Effect.flatMap((request) => AI.Service.use((ai) => ai.transcription.generate(request, options))),
    //   )
}
// Original TypeScript signature (returns Stream.Stream<TranscriptionEvent, AIError, AI.Service>
export function stream(input: TranscriptionRequestInput, options?: AwaitOptions)).
pub fn stream(_input: String /* TranscriptionRequestInput<Model> */, _options: AwaitOptions) {
    // return Stream.unwrap(
    //     requestEffect(input).pipe(
    //       Effect.flatMap((request) => AI.Service.useSync((ai) => ai.transcription.stream(request, options))),
    //     ),
    //   )
}
pub fn stream(_input: TranscriptionRequestInput, _options: AwaitOptions) {
    // return Stream.unwrap(
    //     requestEffect(input).pipe(
    //       Effect.flatMap((request) => AI.Service.useSync((ai) => ai.transcription.stream(request, options))),
    //     ),
    //   )
}
// Original TypeScript signature (returns Effect.Effect<Generation<TranscriptionResponse>, AIError, AI.Service>
export function start(input: TranscriptionRequestInput)).
pub fn start(_input: String /* TranscriptionRequestInput<Model> */) {
    // return requestEffect(input).pipe(Effect.flatMap((request) => AI.Service.use((ai) => ai.transcription.start(request))))
}
pub fn start(_input: TranscriptionRequestInput) {
    // return requestEffect(input).pipe(Effect.flatMap((request) => AI.Service.use((ai) => ai.transcription.start(request))))
}
pub const resume_SOURCE: &str = r#"(
  model: TranscriptionModel,
  token: unknown,
): Effect.Effect<Generation<TranscriptionResponse>, AIError, AI.Service> =>
  AI.Service.use((ai) => ai.transcription.resume(model, token))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Transcription_SOURCE: &str = r#"{
  request,
  generate,
  stream,
  start,
  resume,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// ---------------------------------------------------------------------------
// Model
// ---------------------------------------------------------------------------



// ---------------------------------------------------------------------------
// Request
// ---------------------------------------------------------------------------

const TranscriptionRequestSchema = Schema.Struct({
  model: TranscriptionModelSchema,
  audio: Media.AssetSchema,
  language: Schema.optional(Schema.String),
  prompt: Schema.optional(Schema.String),
  /** Routes that cannot produce the requested granularity fail typed; routes may return more than asked. */
  timestamps: Schema.optional(TranscriptionTimestamps),
  diarize: Schema.optional(Schema.Boolean),
  speakers: Schema.optional(Schema.Int),
  providerOptions: Schema.optional(ProviderOptions),
})

/** A normalized transcription request, the plain object `Transcription.request(...)` returns. */
/** Input accepted by `Transcription.request` and the calls; a `TranscriptionRequest` is also a valid input. */
// ---------------------------------------------------------------------------
// Response and events
// ---------------------------------------------------------------------------

/** Speaker labels are provider-native (`A`, `0`, `spk:0`, `speaker_0`, or a known speaker name). */
const transcriptFields = {
  text: Schema.String,
  segments: Schema.optional(Schema.Array(TranscriptionSegment)),
  words: Schema.optional(Schema.Array(TranscriptionWord)),
  /** Provider-native language as detected or echoed (`en`, `english`, `en_us`), lowercased but not normalized. */
  language: Schema.optional(Schema.String),
  durationSeconds: Schema.optional(Schema.Number),
  usage: Schema.optional(MediaUsage),
  providerMetadata: Schema.optional(ProviderMetadata),
}



const collectResponse = (events: ReadonlyArray<TranscriptionEvent>): Effect.Effect<TranscriptionResponse> => {
  const finish = events.find((event) => event.type === "finish")
  // Every transcription protocol's `finish` emits the terminal event or fails, so a completed stream always has one.
  if (finish === undefined) return Effect.die(new Error("The transcription stream completed without a finish event"))
  const { type: _type, ...transcript } = finish
  return Effect.succeed(new TranscriptionResponse(transcript))
}

// ---------------------------------------------------------------------------
// Request-shaped call API
// ---------------------------------------------------------------------------

/** Normalize transcription request input into a plain `TranscriptionRequest`. */
const validate = Schema.decodeUnknownSync(TranscriptionRequestSchema)

const requestEffect = (input: TranscriptionRequestInput) =>
  tryRequest(() => {
    const normalized = request(input)
    validate(normalized)
    return normalized
  })"#;
