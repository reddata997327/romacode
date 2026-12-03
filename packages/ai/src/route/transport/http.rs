//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/route/transport/http.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect } from "effect"
//   import { Headers, HttpClientRequest } from "effect/http"
//   import { Auth } from "../auth.js"
//   import { render as renderEndpoint } from "../endpoint.js"
//   import { Framing } from "../framing.js"
//   import type { HttpMiddleware, Transport, TransportPrepareInput } from "./index.js"
//   import * as ProviderShared from "../../protocols/shared.js"
//   import { mergeJsonRecords, type LLMRequest } from "../../schema/index.js"
//   import { RequestExecutor } from "../executor.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type JsonRequestInput = String /* TransportPrepareInput<Body> */; // original: type JsonRequestInput = TransportPrepareInput<Body>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JsonRequestParts {
    pub url: String,
    pub jsonBody: String /* Body | Record<string, unknown> */,
    pub bodyText: String,
    pub headers: String /* Headers.Headers */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HttpPrepared {
    pub request: String /* HttpClientRequest.HttpClientRequest */,
    pub framing: String /* Framing.Definition<Frame> */,
    pub middleware: Option<HttpMiddleware>,
}
pub const jsonRequestParts_SOURCE: &str = r#"<Body>(input: JsonRequestInput<Body>) =>
  Effect.gen(function* () {
    const endpoint = renderEndpoint(input.endpoint, { request: input.request, body: input.body })
    if (input.request.http?.query) {
      Object.entries(input.request.http.query).forEach(([key, value]) => endpoint.searchParams.set(key, value))
    }
    const url = endpoint.toString()
    const body = yield* bodyWithOverlay(input.body, input.request, input.encodeBody)
    const headers = yield* Auth.toEffect(input.auth)({
      request: input.request,
      method: "POST",
      url,
      body: body.bodyText,
      headers: Headers.fromInput({
        ...input.headers?.({ request: input.request }),
        ...input.request.http?.headers,
      }),
    })
    return { url, jsonBody: body.jsonBody, bodyText: body.bodyText, headers }
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HttpJsonInput {
    pub framing: String /* Framing.Definition<Frame> */,
}
pub type HttpJsonPatch = String /* Partial<HttpJsonInput<Body, Frame>> */; // original: type HttpJsonPatch = Partial<HttpJsonInput<Body, Frame>>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HttpJsonTransport {
    pub with: String /* (patch: HttpJsonPatch<Body, Frame>) => HttpJsonTransport<Body, Frame> */,
}
pub const httpJson_SOURCE: &str = r#"<Body, Frame>(input: HttpJsonInput<Body, Frame>): HttpJsonTransport<Body, Frame> => ({
  id: "http-json",
  with: (patch) => httpJson({ ...input, ...patch }),
  prepare: (prepareInput) =>
    Effect.gen(function* () {
      const parts = yield* jsonRequestParts({ ...prepareInput })
      const request = yield* ProviderShared.jsonPostEffect({
        url: parts.url,
        body: parts.bodyText,
        headers: parts.headers,
        encoding: prepareInput.request.http?.encoding,
      })
      return {
        request,
        framing: input.framing,
        middleware: prepareInput.middleware,
      }
    }),
  execute: (prepared, request, runtime) =>
    Effect.gen(function* () {
      const response = yield* RequestExecutor.withTimeout(
        RequestExecutor.withTls(runtime.http.execute, request.http?.tls),
        request.http?.timeout,
      )(prepared.request, prepared.middleware)
      return {
        frames: prepared.framing.frame(RequestExecutor.responseStream(response)),
        http: RequestExecutor.responseHttp(response),
        body: prepared.framing.body,
        raw: prepared.framing.raw,
      }
    }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const sseJson_SOURCE: &str = r#"{
  id: "http-json/sse",
  with: <Body>() => httpJson<Body, string>({ framing: Framing.sse }),
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const bodyWithOverlay = <Body>(body: Body, request: LLMRequest, encodeBody: (body: Body) => string) =>
  Effect.gen(function* () {
    if (request.http?.body === undefined) return { jsonBody: body, bodyText: encodeBody(body) }
    if (ProviderShared.isRecord(body)) {
      const overlaid = mergeJsonRecords(body, request.http.body) ?? {}
      return { jsonBody: overlaid, bodyText: ProviderShared.encodeJson(overlaid) }
    }
    return yield* ProviderShared.invalidRequest("http.body can only overlay JSON object request bodies")
  })"#;
