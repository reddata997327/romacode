//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/speech.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema, Stream } from "effect"
//   import { ProgressEvent } from "./generation.js"
//   import { Media } from "./media.js"
//   import { MediaModel, composeRoute, tryRequest } from "./media-model.js"
//   import { MediaRoute } from "./route/media.js"
//   import {
//   import { AI } from "./ai.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type SpeechOptions = String /* MediaModel.Options */; // original: type SpeechOptions = MediaModel.Options
pub type SpeechRoute = String /* MediaRoute.AnyRoute<SpeechRequest, SpeechEvent, SpeechResponse> */; // original: type SpeechRoute = MediaRoute.AnyRoute<SpeechRequest, SpeechEvent, SpeechResponse>
#[derive(Debug, Clone, Default)]
pub struct SpeechModel {
}

impl SpeechModel {
}
pub const SpeechModelSchema_SOURCE: &str = r#"Schema.declare((value): value is SpeechModel => value instanceof SpeechModel, {
  expected: "Speech.Model",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const SpeechVoice_SOURCE: &str = r#"Schema.Union([Schema.String, Schema.Struct({ id: Schema.String })]).annotate({
  identifier: "Speech.Voice",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type SpeechVoice = String /* Schema.Schema.Type<typeof SpeechVoice> */; // original: type SpeechVoice = Schema.Schema.Type<typeof SpeechVoice>
pub type SpeechFormat = String /* OpenString<"mp3" | "wav" | "pcm" | "opus" | "aac" | "flac"> */; // original: type SpeechFormat = OpenString<"mp3" | "wav" | "pcm" | "opus" | "aac" | "flac">
pub const SpeechTimestamp_SOURCE: &str = r#"Schema.Struct({
  text: Schema.String,
  startSeconds: Schema.Number,
  endSeconds: Schema.Number,
}).annotate({ identifier: "Speech.Timestamp" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type SpeechTimestamp = String /* Schema.Schema.Type<typeof SpeechTimestamp> */; // original: type SpeechTimestamp = Schema.Schema.Type<typeof SpeechTimestamp>
pub type SpeechRequest = String /* SpeechModel> = Omit<
  typeof SpeechRequestSchema.Type,
  "model" | "providerOptions" | "format"
> &
  BaseRequest<Model, SpeechModelOptions<Model>> & { readonly format?: SpeechFormat } */; // original: type SpeechRequest = SpeechModel> = Omit<
  typeof SpeechRequestSchema.Type,
  "model" | "providerOptions" | "format"
> &
  BaseRequest<Model, SpeechModelOptions<Model>> & { readonly format?: SpeechFormat }
pub type SpeechModelOptions = String /* Model extends SpeechModel<infer Options> ? Options : never */; // original: type SpeechModelOptions = Model extends SpeechModel<infer Options> ? Options : never
pub type SpeechRequestInput = String /* SpeechModel> = Omit<
  SpeechRequest<Model>,
  "providerOptions"
> & {
  readonly providerOptions?: NoInfer<SpeechModelOptions<Model>>
} */; // original: type SpeechRequestInput = SpeechModel> = Omit<
  SpeechRequest<Model>,
  "providerOptions"
> & {
  readonly providerOptions?: NoInfer<SpeechModelOptions<Model>>
}
#[derive(Debug, Clone, Default)]
pub struct SpeechResponse {
}

impl SpeechResponse {
}
pub const SpeechAudioDeltaEvent_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("audio-delta"),
  chunk: Schema.Uint8Array,
}).annotate({ identifier: "Speech.Event.AudioDelta" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const SpeechTimestampsEvent_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("timestamps"),
  items: Schema.Array(SpeechTimestamp),
}).annotate({ identifier: "Speech.Event.Timestamps" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const SpeechFinishEvent_SOURCE: &str = r#"Schema.Struct({
  type: Schema.tag("finish"),
  audio: Media.AssetSchema,
  usage: Schema.optional(MediaUsage),
  providerMetadata: Schema.optional(ProviderMetadata),
}).annotate({ identifier: "Speech.Event.Finish" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const SpeechEvent_SOURCE: &str = r#"Schema.Union([
  ProgressEvent,
  SpeechAudioDeltaEvent,
  SpeechTimestampsEvent,
  SpeechFinishEvent,
]).pipe(Schema.toTaggedUnion("type"))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type SpeechEvent = String /* Schema.Schema.Type<typeof SpeechEvent> */; // original: type SpeechEvent = Schema.Schema.Type<typeof SpeechEvent>
pub const request_SOURCE: &str = r#"<const Model extends SpeechModel>(input: SpeechRequestInput<Model>): SpeechRequest<Model> => ({
  ...input,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns Effect.Effect<SpeechResponse, AIError, AI.Service>
export function generate(input: SpeechRequestInput)).
pub fn generate(_input: String /* SpeechRequestInput<Model> */) {
    // return requestEffect(input).pipe(Effect.flatMap((request) => AI.Service.use((ai) => ai.speech.generate(request))))
}
pub fn generate(_input: SpeechRequestInput) {
    // return requestEffect(input).pipe(Effect.flatMap((request) => AI.Service.use((ai) => ai.speech.generate(request))))
}
// Original TypeScript signature (returns Stream.Stream<SpeechEvent, AIError, AI.Service>
export function stream(input: SpeechRequestInput)).
pub fn stream(_input: String /* SpeechRequestInput<Model> */) {
    // return Stream.unwrap(
    //     requestEffect(input).pipe(Effect.flatMap((request) => AI.Service.useSync((ai) => ai.speech.stream(request)))),
    //   )
}
pub fn stream(_input: SpeechRequestInput) {
    // return Stream.unwrap(
    //     requestEffect(input).pipe(Effect.flatMap((request) => AI.Service.useSync((ai) => ai.speech.stream(request)))),
    //   )
}
pub const Speech_SOURCE: &str = r#"{
  request,
  generate,
  stream,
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

/** Provider-native: a name on OpenAI and Gemini, a voice id on ElevenLabs and Cartesia; `{ id }` is an OpenAI custom voice. */
/** Granularity is provider-native: characters on ElevenLabs, words on Cartesia. */
const SpeechRequestSchema = Schema.Struct({
  model: SpeechModelSchema,
  text: Schema.String,
  voice: Schema.optional(SpeechVoice),
  format: Schema.optional(Schema.String),
  speed: Schema.optional(Schema.Number),
  language: Schema.optional(Schema.String),
  instructions: Schema.optional(Schema.String),
  timestamps: Schema.optional(Schema.Boolean),
  providerOptions: Schema.optional(ProviderOptions),
})

/** A normalized speech request, the plain object `Speech.request(...)` returns. */
/** Input accepted by `Speech.request` and the calls; a `SpeechRequest` is also a valid input. */
// ---------------------------------------------------------------------------
// Response and events
// ---------------------------------------------------------------------------

) {}

/** `audio` is every `audio-delta` chunk concatenated, so the route holds the whole clip in memory until `finish`. */
const collectResponse = (events: ReadonlyArray<SpeechEvent>): Effect.Effect<SpeechResponse> => {
  const finish = events.find((event) => event.type === "finish")
  // Every speech protocol's `finish` emits the terminal event or fails, so a completed stream always has one.
  if (finish === undefined) return Effect.die(new Error("The speech stream completed without a finish event"))
  const timestamps = events.filter((event) => event.type === "timestamps").flatMap((event) => event.items)
  return Effect.succeed(
    new SpeechResponse({
      audio: finish.audio,
      timestamps: timestamps.length === 0 ? undefined : timestamps,
      usage: finish.usage,
      providerMetadata: finish.providerMetadata,
    }),
  )
}

// ---------------------------------------------------------------------------
// Request-shaped call API
// ---------------------------------------------------------------------------

/** Normalize speech request input into a plain `SpeechRequest`. */
const validate = Schema.decodeUnknownSync(SpeechRequestSchema)

const requestEffect = (input: SpeechRequestInput) =>
  tryRequest(() => {
    const normalized = request(input)
    validate(normalized)
    return normalized
  })"#;
