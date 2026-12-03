//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/route/protocol.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema, type Effect } from "effect"
//   import type {
//   import { flattenRequest } from "../protocols/shared.js"
//   import type { ToolUpdateEncoding } from "../tool-updates.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Protocol {
    pub id: ProtocolID,
    pub body: String /* ProtocolBody<Body> */,
    pub stream: String /* ProtocolStream<Frame, Event, State> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProtocolBody {
    pub schema: String /* Schema.Codec<Body, unknown> */,
    pub from: String /* (request: LLMRequest) => Effect.Effect<Body, AIError> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProtocolStream {
    pub event: String /* Schema.Codec<Event, Frame> */,
    pub initial: String /* (request: LLMRequest) => State */,
    pub step: String /* (state: State, event: Event) => Effect.Effect<readonly [State, ReadonlyArray<StreamEvent>], AIError> */,
    pub terminal: Option<String /* (event: Event) => boolean */>,
    pub onHalt: Option<String /* (state: State) => Effect.Effect<ReadonlyArray<StreamEvent>, AIError> */>,
}
pub const make_SOURCE: &str = r#"<Body, Frame, Event, State>(
  input: Protocol<Body, Frame, Event, State>,
): Protocol<Body, Frame, Event, State> =>
  input.namespaces
    ? input
    : { ...input, body: { ...input.body, from: (request) => input.body.from(flattenRequest(request)) } }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const jsonEvent_SOURCE: &str = r#"<const S extends Schema.Top>(schema: S) => Schema.fromJsonString(schema)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The semantic API contract of one model server family.
 *
 * A `Protocol` owns the parts of a route that are intrinsic to "what does
 * this API look like": how a common `LLMRequest` becomes a provider-native
 * body, what schema that body must satisfy before it is JSON-encoded, and
 * how the streaming response decodes back into common `StreamEvent`s.
 *
 * Examples:
 *
 * - `OpenAIChat.protocol` — chat completions style
 * - `OpenResponses.protocol` — provider-neutral Responses API baseline
 * - `OpenAIResponses.protocol` — OpenAI extensions to that baseline
 * - `AnthropicMessages.protocol` — messages API with content blocks
 * - `Gemini.protocol` — generateContent
 * - `BedrockConverse.protocol` — Converse with binary event-stream framing
 *
 * A `Protocol` is **not** a deployment. It does not know which URL, which
 * headers, or which auth scheme to use. Those are deployment concerns owned
 * by `Route.make(...)` along with the chosen `Endpoint`, `Auth`,
 * and `Framing`. This separation is what lets DeepSeek, TogetherAI, Cerebras,
 * etc. all reuse `OpenAIChat.protocol` without forking 300 lines per provider.
 *
 * The four type parameters reflect the pipeline:
 *
 * - `Body` — provider-native request body candidate. `Route.make(...)`
 *   validates and JSON-encodes it with `body.schema`.
 * - `Frame` — one unit of the framed response stream. SSE: a JSON data
 *   string. AWS event stream: a parsed binary frame.
 * - `Event` — schema-decoded provider event produced from one frame.
 * - `State` — accumulator threaded through `stream.step` to translate event
 *   sequences into `StreamEvent` sequences.
 */
pers around another `body.from` must forward it. */
  readonly supportsEffortUpdates?: (request: LLMRequest) => boolean
  /** Tool changes `body.from` can send in place of `Message.tools(...)` markers; wrappers around another `body.from` must forward it. */
  readonly toolUpdates?: ToolUpdateEncoding
  /** Whether `body.from` sends tool namespaces natively; otherwise `make` hands it flattened requests. Wrappers around another `body.from` must forward it. */
  readonly namespaces?: boolean
  /** Tool schema sanitizer for every model on this protocol unless the model's compatibility sets one; wrappers around another `body.from` must forward it. */
  readonly sanitizer?: LanguageModelSanitizerCompatibility
}





/**
 * Construct a `Protocol` from its body and stream pieces:
 *
 * - `body.schema` infers the provider-native request body shape.
 * - `body.from` ties the common `LLMRequest` to the provider body.
 * - `stream.event` infers the decoded streaming event and the wire frame.
 * - `stream.initial`, `stream.step`, and `stream.onHalt` infer the parser state.
 *
 * Provider implementations should usually call `Protocol.make({ ... })`
 * without explicit type arguments; the schemas and parser functions are the
 * source of truth.
 */"#;
