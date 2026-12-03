//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/test-ai.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Layer, Stream } from "effect"
//   import { AI } from "./ai.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Implementation = String /* Partial<
  Pick<Interface, "stream" | "generate" | "compact"> & {
    readonly [Group in Exclude<keyof Interface, "stream" | "generate" | "compact">]: Partial<Interface[Group]>
  }
> */; // original: type Implementation = Partial<
  Pick<Interface, "stream" | "generate" | "compact"> & {
    readonly [Group in Exclude<keyof Interface, "stream" | "generate" | "compact">]: Partial<Interface[Group]>
  }
>
pub const make_SOURCE: &str = r#"(implementation: Implementation): Interface => ({
  stream: implementation.stream ?? stream("stream"),
  generate: implementation.generate ?? effect("generate"),
  compact: implementation.compact ?? effect("compact"),
  image: {
    generate: implementation.image?.generate ?? effect("image.generate"),
    stream: implementation.image?.stream ?? stream("image.stream"),
    start: implementation.image?.start ?? effect("image.start"),
    status: implementation.image?.status ?? effect("image.status"),
    result: implementation.image?.result ?? effect("image.result"),
    cancel: implementation.image?.cancel ?? effect("image.cancel"),
  },
  video: {
    start: implementation.video?.start ?? effect("video.start"),
    status: implementation.video?.status ?? effect("video.status"),
    result: implementation.video?.result ?? effect("video.result"),
    cancel: implementation.video?.cancel ?? effect("video.cancel"),
  },
  speech: {
    generate: implementation.speech?.generate ?? effect("speech.generate"),
    stream: implementation.speech?.stream ?? stream("speech.stream"),
    start: implementation.speech?.start ?? effect("speech.start"),
    resume: implementation.speech?.resume ?? effect("speech.resume"),
  },
  transcription: {
    generate: implementation.transcription?.generate ?? effect("transcription.generate"),
    stream: implementation.transcription?.stream ?? stream("transcription.stream"),
    start: implementation.transcription?.start ?? effect("transcription.start ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const layer_SOURCE: &str = r#"(implementation: Implementation) => Layer.succeed(AI.Service, make(implementation))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Interface = AI.Interface

/** Any part of `AI`: text operations at the top, and any subset of each media group. */
/**
 * A full `AI` service from the parts a test provides. Calling anything else fails with a
 * "not implemented in this test" defect, so unexpected calls show up instead of reaching a provider.
 */
/** `AI` provided by `make(implementation)`. */
const notImplemented = (operation: string) => new Error(`AI.${operation} is not implemented in this test`)

const effect = (operation: string) => () => Effect.die(notImplemented(operation))

const stream = (operation: string) => () => Stream.die(notImplemented(operation))"#;
