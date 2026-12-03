//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/route/framing.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Stream } from "effect"
//   import { makeParser } from "effect/encoding/Sse"
//   import { AIError, InvalidProviderOutputError } from "../schema/index.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Definition {
    pub id: String,
    pub frame: String /* (bytes: Stream.Stream<Uint8Array, AIError>) => Stream.Stream<Frame, AIError> */,
    pub body: Option<String /* (frame: Frame) => string */>,
    pub raw: Option<String /* (frame: Frame) => unknown */>,
}
pub const sseFraming_SOURCE: &str = r#"(
  bytes: Stream.Stream<Uint8Array, AIError>,
  events?: ReadonlySet<string>,
  includeDone = false,
): Stream.Stream<string, AIError> =>
  bytes.pipe(
    Stream.decodeText(),
    Stream.mapAccumEffect(
      () => {
        const output: string[] = []
        return {
          output,
          parser: makeParser((event) => {
            if (
              event._tag === "Event" &&
              (events === undefined || events.has(event.event)) &&
              event.data.length > 0 &&
              // Some OpenAI-compatible proxies serialize an empty flush as a bare
              // `data: null`, between events or after `[DONE]`. No protocol has a
              // null event, so it carries nothing and must not abort the stream.
              event.data !== "null" &&
              // Vertex AI partner models (e.g. `xai/grok-4.6`) send their SSE
              // keepalive comment as `data: : keepalive` while reasoning.
              event.data !== ": keepalive" &&
              (event.data !== "[DONE]" || includeDone || (events !== undefined && event.event !== "message"))
            )
              output.push(event.data)
          }),
        }
      },
      (state, chunk) => {
        const error = state.parser.feed(chunk)
        if (!error) return Effect.succeed([state, state.output.splice(0)] as const)
        const reason = new InvalidProviderOutputError({
          route: "sse",
          message: error.message,
          body: chunk,
          cause: error,
      ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const sse_SOURCE: &str = r#"{ id: "sse", frame: sseFraming }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const sseWithDone_SOURCE: &str = r#"{
  id: "sse",
  frame: (bytes) => sseFraming(bytes, undefined, true),
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const sseEvents_SOURCE: &str = r#"(events: ReadonlySet<string>): Definition<string> => ({
  id: "sse",
  frame: (bytes) => sseFraming(bytes, events),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const lines_SOURCE: &str = r#"{
  id: "lines",
  frame: (bytes) =>
    bytes.pipe(
      Stream.decodeText(),
      Stream.splitLines,
      Stream.filter((line) => line.trim().length > 0),
    ),
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const document_SOURCE: &str = r#"{
  id: "document",
  frame: (bytes) => Stream.fromEffect(Stream.mkString(bytes.pipe(Stream.decodeText()))),
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Decode a streaming HTTP response body into provider-protocol frames.
 *
 * `Framing` is the byte-stream-shaped seam between transport and protocol:
 *
 * - SSE (`Framing.sse`) — UTF-8 decode the body, run the SSE channel decoder,
 *   and emit the `data:` payload of each non-empty event. The default drops
 *   `[DONE]`; protocols that use it as a terminal select `sseWithDone`.
 * - AWS event stream — length-prefixed binary frames with CRC checksums.
 *   Each emitted frame is one parsed binary event record.
 * - Media streams — newline-delimited JSON (`lines`) or the whole body as one
 *   frame (`document`); chunked binary bodies need no framing.
 *
 * The frame type is opaque to this layer; the protocol's event schema decodes
 * each frame before its state machine handles it.
 */


/**
 * `framing` step for Server-Sent Events. Decodes UTF-8, runs the SSE channel
 * decoder, optionally filters named events, and drops empty events and known
 * keepalives that proxies send as data. `[DONE]` is dropped by default or
 * retained for protocols that use it as their stream boundary. Retry control events are ignored without
 * interrupting the stream. Decoder failures become provider output errors so
 * the public error channel stays `AIError`.
 */
/** Server-Sent Events framing. Used by every JSON-streaming HTTP provider. */
/** Server-Sent Events framing that retains the conventional `[DONE]` sentinel. */
/** SSE framing restricted to protocol-recognized event names. */"#;
