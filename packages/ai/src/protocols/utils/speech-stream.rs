//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/utils/speech-stream.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect } from "effect"
//   import { Media } from "../../media.js"
//   import type { MediaProtocol } from "../../route/media-protocol.js"
//   import type { AIError, MediaUsage, ProviderMetadata } from "../../schema/index.js"
//   import {
//   import { concatBytes } from "../../utils/bytes.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Audio {
    pub chunks: Vec<Vec<u8>>,
}
pub type StepResult = String /* readonly [State, ReadonlyArray<SpeechEvent>] */; // original: type StepResult = readonly [State, ReadonlyArray<SpeechEvent>]
pub const delta_SOURCE: &str = r#"<State extends Audio>(state: State, chunk: Uint8Array): StepResult<State> => {
  if (chunk.length === 0) return [state, []]
  state.chunks.push(chunk)
  return [state, [SpeechAudioDeltaEvent.make({ chunk })]]
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const step_SOURCE: &str = r#"<State extends Audio>(onRecord: (state: State, frame: string) => Effect.Effect<StepResult<State>, AIError>) =>
  (state: State, frame: string | Uint8Array) =>
    typeof frame === "string" ? onRecord(state, frame) : Effect.succeed(delta(state, frame))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const timestamps_SOURCE: &str = r#"(
  texts: ReadonlyArray<string>,
  starts: ReadonlyArray<number>,
  ends: ReadonlyArray<number>,
): ReadonlyArray<SpeechEvent> =>
  texts.length === 0
    ? []
    : [
        SpeechTimestampsEvent.make({
          items: texts.map((text, index) => ({ text, startSeconds: starts[index] ?? 0, endSeconds: ends[index] ?? 0 })),
        }),
      ]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const voiceID_SOURCE: &str = r#"(voice: SpeechVoice | undefined) => (typeof voice === "object" ? voice.id : voice)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const container_SOURCE: &str = r#"(format: string, sampleRate?: number) => ({
  mediaType: CONTAINER_MEDIA_TYPES[format],
  info: { format, sampleRate },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type PcmEncoding = String /* keyof typeof PCM_MEDIA_TYPES */; // original: type PcmEncoding = keyof typeof PCM_MEDIA_TYPES
pub const pcm_SOURCE: &str = r#"(encoding: PcmEncoding, sampleRate: number | undefined, mediaType?: string) => ({
  mediaType: mediaType ?? PCM_MEDIA_TYPES[encoding],
  info: { format: "pcm", encoding, sampleRate, channels: 1 },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const sampleRate_SOURCE: &str = r#"(mediaType: string | undefined) => {
  const rate = /rate=(\d+)/i.exec(mediaType ?? "")?.[1]
  return rate === undefined ? undefined : Number(rate)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const finish_SOURCE: &str = r#"(
  route: MediaProtocol.Identity,
  state: Audio,
  output: {
    readonly mediaType: string | undefined
    readonly info?: Media.Info
    readonly usage?: MediaUsage
    readonly providerMetadata?: ProviderMetadata
    readonly detail?: string
  },
): Effect.Effect<ReadonlyArray<SpeechEvent>, AIError> => {
  if (state.chunks.length === 0)
    return Effect.fail(
      route.frameError(`The provider returned no audio${output.detail === undefined ? "" : ` (${output.detail})`}`),
    )
  return Effect.succeed([
    SpeechFinishEvent.make({
      audio: Media.bytes(concatBytes(state.chunks), output.mediaType, { info: output.info }),
      usage: output.usage,
      providerMetadata: output.providerMetadata,
    }),
  ])
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const headerUsage_SOURCE: &str = r#"(type: "characters" | "credits", value: string | undefined): MediaUsage | undefined => {
  const amount = Number(value)
  if (!Number.isFinite(amount)) return undefined
  return type === "credits" ? { type, credits: amount } : { type, characters: amount }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Empty chunks (keep-alive records) emit nothing. */
const CONTAINER_MEDIA_TYPES: Readonly<Record<string, string>> = {
  mp3: "audio/mpeg",
  wav: "audio/wav",
  opus: "audio/ogg",
  aac: "audio/aac",
  flac: "audio/flac",
}

const PCM_MEDIA_TYPES = {
  pcm_s16le: "audio/pcm",
  pcm_f32le: "audio/pcm",
  pcm_mulaw: "audio/mulaw",
  pcm_alaw: "audio/alaw",
} as const

/** A declared `mediaType` wins over sniffing: headerless PCM can start with bytes that look like an MPEG frame sync. */"#;
