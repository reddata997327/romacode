//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/lib/http.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Fiber, Layer, Ref } from "effect"
//   import * as TestClock from "effect/testing/TestClock"
//   import { HttpClient, HttpClientError, HttpClientRequest, HttpClientResponse } from "effect/http"
//   import { AI } from "../../src/effect.js"
//   import { RequestExecutor } from "../../src/route.js"
//   import type { Service as RequestExecutorService } from "../../src/route/executor.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct HandlerInput {
    pub request: String /* HttpClientRequest.HttpClientRequest */,
    pub text: String,
    pub respond: String /* ( */,
    pub body: String /* ConstructorParameters<typeof Response>[0], */,
    pub init: Option<String /* ResponseInit, */>,
}
pub type Handler = String /* (
  input: HandlerInput,
) => Effect.Effect<HttpClientResponse.HttpClientResponse, HttpClientError.HttpClientError> */; // original: type Handler = (
  input: HandlerInput,
) => Effect.Effect<HttpClientResponse.HttpClientResponse, HttpClientError.HttpClientError>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Call {
    pub method: String,
    pub url: String,
    pub headers: Headers,
    pub body: String,
}
pub const observe_SOURCE: &str = r#"(calls: Array<Call>, input: HandlerInput) =>
  Effect.gen(function* () {
    const web = yield* HttpClientRequest.toWeb(input.request).pipe(Effect.orDie)
    const call = { method: web.method, url: web.url, headers: web.headers, body: input.text }
    calls.push(call)
    return { call, nth: calls.filter((seen) => seen.method === call.method && seen.url === call.url).length }
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const json_SOURCE: &str = r#"(input: HandlerInput, value: unknown, init?: ResponseInit) =>
  input.respond(JSON.stringify(value), { ...init, headers: { "content-type": "application/json", ...init?.headers } })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const settle_SOURCE: &str = r#"<A, E, R>(program: Effect.Effect<A, E, R>, seconds: number) =>
  Effect.gen(function* () {
    const fiber = yield* Effect.forkChild(program, { startImmediately: true })
    for (let i = 0"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const handlerLayer_SOURCE: &str = r#"(handler: Handler): Layer.Layer<HttpClient.HttpClient> =>
  Layer.succeed(
    HttpClient.HttpClient,
    HttpClient.make((request) =>
      Effect.gen(function* () {
        const web = yield* HttpClientRequest.toWeb(request).pipe(Effect.orDie)
        const text = yield* Effect.promise(() => web.text())
        return yield* handler({
          request,
          text,
          respond: (body, init) => HttpClientResponse.fromWeb(request, new Response(body, init)),
        })
      }),
    ),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type RuntimeEnv = String /* RequestExecutorService | AI.Service */; // original: type RuntimeEnv = RequestExecutorService | AI.Service
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SystemError {
    pub code: String,
}
pub const systemError_SOURCE: &str = r#"(code: string, message: string): SystemError => Object.assign(new Error(message), { code })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const runtimeLayer_SOURCE: &str = r#"(layer: Layer.Layer<HttpClient.HttpClient>): Layer.Layer<RuntimeEnv> => {
  const requestExecutorLayer = RequestExecutor.layer.pipe(Layer.provide(layer))
  return Layer.mergeAll(requestExecutorLayer, AI.layer.pipe(Layer.provide(requestExecutorLayer)))
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const fixedResponse_SOURCE: &str = r#"(
  body: ConstructorParameters<typeof Response>[0],
  init: ResponseInit = { headers: SSE_HEADERS },
) => runtimeLayer(handlerLayer((input) => Effect.succeed(input.respond(body, init))))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const dynamicResponse_SOURCE: &str = r#"(handler: Handler) => runtimeLayer(handlerLayer(handler))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const truncatedStream_SOURCE: &str = r#"(chunks: ReadonlyArray<string>, error: Error = new Error("connection reset")) =>
  dynamicResponse((input) =>
    Effect.sync(() => {
      const encoder = new TextEncoder()
      let index = 0
      const stream = new ReadableStream({
        pull(controller) {
          const chunk = chunks[index]
          if (chunk !== undefined) {
            index++
            controller.enqueue(encoder.encode(chunk))
            return
          }
          controller.error(error)
        },
      })
      return input.respond(stream, { headers: SSE_HEADERS })
    }),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const scriptedResponses_SOURCE: &str = r#"(bodies: ReadonlyArray<string>, init: ResponseInit = { headers: SSE_HEADERS }) => {
  if (bodies.length === 0) throw new Error("scriptedResponses requires at least one body")
  return Layer.unwrap(
    Effect.gen(function* () {
      const cursor = yield* Ref.make(0)
      return dynamicResponse((input) =>
        Effect.gen(function* () {
          const index = yield* Ref.getAndUpdate(cursor, (n) => n + 1)
          return input.respond(bodies[index] ?? bodies[bodies.length - 1], init)
        }),
      )
    }),
  )
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Record every request and tell the handler how many times this exact method+URL has been seen (1-based). */
/** Fork the polling program, let the test clock cover `seconds` of polling, and join. */
 i < seconds && fiber.pollUnsafe() === undefined; i++) {
      yield* TestClock.withLive(Effect.sleep("1 millis"))
      yield* TestClock.adjust("1 second")
    }
    return yield* Fiber.join(fiber)
  })



const SSE_HEADERS = { "content-type": "text/event-stream" } as const

/**
 * Layer that returns a single fixed response body. Use for stream-parser
 * fixture tests where the request shape is irrelevant. The body type widens
 * to whatever `Response` accepts so binary fixtures (`Uint8Array`,
 * `ReadableStream`, etc.) flow through without casts.
 */
/**
 * Layer that builds a response per request. Useful for echo servers.
 */
/**
 * Layer that emits the supplied SSE chunks and then aborts mid-stream. Used to
 * exercise transport errors that surface during parsing.
 */
/**
 * Layer that returns successive bodies on each request. Useful for scripting
 * multi-step model exchanges (e.g. tool-call loops). The last body in the
 * array is reused if the test makes more requests than scripted.
 */"#;
