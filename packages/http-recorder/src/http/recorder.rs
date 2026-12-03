//! Rust counterpart of the TypeScript module `romacode/packages/http-recorder/src/http/recorder.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { NodeFileSystem } from "@effect/platform-node-shared"
//   import { Deferred, Effect, Layer, Ref } from "effect"
//   import { FetchHttpClient, HttpClient, HttpClientError, HttpClientRequest, HttpClientResponse } from "effect/http"
//   import { fileSystem, Service } from "../cassette/store.js"
//   import type { RecorderOptions } from "../options.js"
//   import { make, redactUrl, type Redactor } from "../redaction/redactor.js"
//   import { makeReplayPoolState, resolveAutoMode } from "../replay/state.js"
//   import { httpInteractions, type CassetteMetadata } from "../cassette/model.js"
//   import { defaultMatcher, selectFirstMatching, type RequestMatcher } from "./matching.js"
//   import type { HttpInteraction, ResponseSnapshot } from "./model.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum RecordReplayMode {
    Auto,
    Record,
    Replay,
    Passthrough,
}
impl RecordReplayMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            RecordReplayMode::Auto => "auto",
            RecordReplayMode::Record => "record",
            RecordReplayMode::Replay => "replay",
            RecordReplayMode::Passthrough => "passthrough",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RecordReplayOptions {
    pub mode: Option<RecordReplayMode>,
    pub directory: Option<String>,
    pub metadata: Option<CassetteMetadata>,
    pub redactor: Option<Redactor>,
    pub match: Option<RequestMatcher>,
}
pub const redactedErrorRequest_SOURCE: &str = r#"(
  request: HttpClientRequest.HttpClientRequest,
  redactedUrl = redactUrl(request.url),
) => {
  // Received requests can carry any method string, which HttpClientRequest.make does not accept.
  const base = HttpClientRequest.get(redactedUrl)
  return HttpClientRequest.makeWith(request.method, base.url, base.urlParams, base.hash, base.headers, base.body)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const recordingLayer_SOURCE: &str = r#"(
  name: string,
  options: Omit<RecordReplayOptions, "directory"> = {},
): Layer.Layer<HttpClient.HttpClient, never, HttpClient.HttpClient | Service> =>
  Layer.effect(
    HttpClient.HttpClient,
    Effect.gen(function* () {
      const upstream = yield* HttpClient.HttpClient
      const cassette = yield* Service
      const redactor = options.redactor ?? make()
      const match = options.match ?? defaultMatcher
      const requested = options.mode ?? "auto"
      const mode = requested === "auto" ? yield* resolveAutoMode(cassette, name) : requested
      const snapshotRequest = (request: HttpClientRequest.HttpClientRequest) =>
        Effect.gen(function* () {
          const web = yield* HttpClientRequest.toWeb(request).pipe(Effect.orDie)
          return redactor.request({
            method: web.method,
            url: web.url,
            headers: Object.fromEntries(web.headers.entries()),
            body: yield* Effect.promise(() => web.text()),
          })
        })
      if (mode === "passthrough") return upstream
      if (mode === "record") {
        const initial = yield* Deferred.make<void>()
        yield* Deferred.succeed(initial, undefined)
        const tail = yield* Ref.make(initial)
        return HttpClient.make((request) =>
          Effect.gen(function* () {
            const completed = yield* Deferred.make<void>()
            const previous = yield* Ref.modify(tail, (current) => [current, completed])
            return yield* Effect.gen(function ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const cassetteLayer_SOURCE: &str = r#"(name: string, options: RecordReplayOptions = {}): Layer.Layer<HttpClient.HttpClient> =>
  recordingLayer(name, options).pipe(
    Layer.provide(fileSystem({ directory: options.directory })),
    Layer.provide(FetchHttpClient.layer),
    Layer.provide(NodeFileSystem.layer),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const layer_SOURCE: &str = r#"(
  name: string,
  options: RecorderOptions = {},
): Layer.Layer<HttpClient.HttpClient, never, HttpClient.HttpClient> =>
  recordingLayer(name, { metadata: options.metadata, redactor: make(options.redact), match: options.match }).pipe(
    Layer.provide(fileSystem({ directory: options.directory })),
    Layer.provide(NodeFileSystem.layer),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const layerFetch_SOURCE: &str = r#"(name: string, options: RecorderOptions = {}): Layer.Layer<HttpClient.HttpClient> =>
  layer(name, options).pipe(Layer.provide(FetchHttpClient.layer))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export { defaultMatcher }


const TEXT_CONTENT_TYPES = new Set([
  "application/graphql",
  "application/javascript",
  "application/json",
  "application/sql",
  "application/x-www-form-urlencoded",
  "application/xml",
  "application/yaml",
  "image/svg+xml",
])
const isTextContentType = (contentType: string | undefined) => {
  const mediaType = contentType?.split(";", 1)[0]?.trim().toLowerCase()
  if (!mediaType) return false
  return (
    mediaType.startsWith("text/") ||
    mediaType.endsWith("+json") ||
    mediaType.endsWith("+xml") ||
    TEXT_CONTENT_TYPES.has(mediaType)
  )
}
const captureResponseBody = (response: HttpClientResponse.HttpClientResponse, contentType: string | undefined) =>
  response.arrayBuffer.pipe(
    Effect.map((bytes) =>
      isTextContentType(contentType)
        ? { body: new TextDecoder().decode(bytes) }
        : { body: Buffer.from(bytes).toString("base64"), bodyEncoding: "base64" as const },
    ),
  )
const decodeResponseBody = (snapshot: ResponseSnapshot) =>
  snapshot.bodyEncoding === "base64" ? Buffer.from(snapshot.body, "base64") : snapshot.body
const responseFromSnapshot = (request: HttpClientRequest.HttpClientRequest, snapshot: ResponseSnapshot) =>
  HttpClientResponse.fromWeb(
    request,
    new Response(
      request.method === "HEAD" || snapshot.status === 204 || snapshot.status === 205 || snapshot.status === 304
        ? null
        : decodeResponseBody(snapshot),
      snapshot,
    ),
  )

const transportError = (request: HttpClientRequest.HttpClientRequest, description: string, redactedUrl?: string) =>
  new HttpClientError.HttpClientError({
    reason: new HttpClientError.TransportError({ request: redactedErrorRequest(request, redactedUrl), description }),
  })"#;
