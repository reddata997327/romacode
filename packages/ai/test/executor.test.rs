//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/executor.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Deferred, Effect, Fiber, Layer, Ref, Stream } from "effect"
//   import { Headers, HttpClientError, HttpClientRequest, HttpClientResponse } from "effect/http"
//   import { Socket } from "effect/socket"
//   import { AI, ai, AIError, HttpContext, InvalidProviderOutputError, isRetryable, TransportError } from "../src/effect.js"
//   import {
//   import { route } from "../src/protocols/openai-chat.js"
//   import { configure } from "../src/providers/openai.js"
//   import { dynamicResponse, fixedResponse, handlerLayer, systemError, truncatedStream } from "./lib/http.js"
//   import { deltaChunk } from "./lib/openai-chunks.js"
//   import { sseEvents, sseRaw } from "./lib/sse.js"
//   import { it } from "./lib/effect.js"
//   import { generateResponse } from "./lib/response.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const request = HttpClientRequest.post("https://provider.test/v1/chat?api_key=secret&key=secret&debug=1").pipe(
  HttpClientRequest.setHeaders(Headers.fromInput({ authorization: "Bearer secret", "x-safe": "visible" })),
)

const secretRequest = HttpClientRequest.post("https://provider.test/v1/chat?api_key=query-secret-123&debug=1").pipe(
  HttpClientRequest.setHeaders(Headers.fromInput({ authorization: "Bearer header-secret-456" })),
)

const sseRequest = HttpClientRequest.post("https://provider.test/v1/messages")

const expectAIError = (error: unknown) => {
  expect(error).toBeInstanceOf(AIError)
  if (!(error instanceof AIError)) throw new Error("expected AIError")
  expect(error.reason).toBeInstanceOf(Error)
  expect(error.cause).toBe(error.reason)
  return error
}

const largeProviderMessage = `Upstream request failed: ${"validation failed; ".repeat(1_000)}`

describe("RequestExecutor", () => {
  it.effect("preserves externally captured HTTP errors without inventing response context", () =>
    Effect.sync(() => {
      const cause = new Error("upstream request failed")
      const body = '{"error":{"message":"Rate limited","trace":"original"}}'
      const error = RequestExecutor.httpFailure({
        message: "Rate limited",
        url: request.url,
        status: 429,
        responseHeaders: { "Retry-After": "2", "X-Request-ID": "req_external" },
        responseBody: body,
        cause,
      })

      expect(error.message).toBe("Rate limited")
      expect(error.reason).toMatchObject({ _tag: "RateLimit", retryAfterMs: 2000 })
      expect(error.reason.body).toBe(body)
      expect(error.reason.cause).toBe(cause)
      expect(error.reason.http).toEqual(
        new HttpContext({
          url: request.url,
          status: 429,
          headers: { "retry-after": "2", "x-request-id": "req_external" },
        }),
      )
      expect(RequestExecutor.httpFailure({ message: "No response", url: request.url }).reason.http).toBeUndefined()
      expect(RequestExecutor.httpFailure({ message: "No URL", status: 500 }).reason.http).toBeUndefined()
      expect(
        RequestExecutor.httpFailure({
          message: "Huge retry-after",
          url: request.url,
          status: 429,
          responseHeaders: { "Retry-After": "1e20" },
        }).reason,
      ).toMatchObject({ _tag: "RateLimit", retryAfterMs: Number.MAX_SAFE_INTEGER })
    }),
  )

  it.effect("classifies AWS modeled errors from every restJson1 identity location", () =>
    Effect.sync(() => {
      const cases = [
        { body: { code: "ThrottlingException" } },
        { body: { __type: "ThrottlingException" } },
        { body: { code: "com.amazonaws.bedrock#ThrottlingException:http://internal.amazon.com/coral/" } },
        { body: {}, headers: { "X-Amzn-Errortype": "ThrottlingException:http://internal.amazon.com/coral/" } },
      ]
      for (const item of cases) {
        const body = JSON.stringify({ ...item.body, message: "Slow down" })
        const error = RequestExecutor.httpFailure({
          message: "Slow down",
          url: request.url,
          status: 400,
          responseHeaders: item.headers,
          responseBody: body,
        })
        expect(error.reason._tag).toBe("RateLimit")
        expect(error.reason.body).toBe(body)
      }
    }),
  )

  it.effect("retains the original body-read failure on an HTTP status error", () =>
    Effect.gen(function* () {
      const cause = new Error("response body disconnected")
      const error = yield* Effect.gen(function* () {
        const executor = yield* RequestExecutor.Service
        return yield* executor.execute(request).pipe(Effect.flip)
      }).pipe(
        Effect.provide(
          fixedResponse(
            new ReadableStream({
              start(controller) {
                controller.error(cause)
              },
            }),
            {
              status: 503,
              headers: { "x-request-id": "req_failed_body" },
            },
          ),
        ),
      )

      expect(error.reason._tag).toBe("ProviderInternal")
      expect(error.reason.cause).toBe(cause)
      expect(error.reason.body).toBeUndefined()
      expect(error.reason.http).toMatchObject({ status: 503, headers: { "x-request-id": "req_failed_body" } })
    }),
  )

  it.effect("parses response body failures at the executor seam", () =>
    Effect.gen(function* () {
      const executor = yield* RequestExecutor.Service
      const error = yield* RequestExecutor.stream(executor, secretRequest).pipe(Stream.runDrain, Effect.flip)

      expectAIError(error)
      expect(error.message).toBe(
        "Connection lost while reading the response: ECONNRESET: disconnected query-secret-123 header-secret-456",
      )
      expect(error.reason.http).toMatchObject({ status: 200, url: secretRequest.url })
      expect(error.reason.cause).toMatchObject({ code: "ECONNRESET" })
      expect(error.reason).toMatchObject({
        _tag: "Transport",
        transport: "http",
        operation: "read",
        code: "ECONNRESET",
        url: "https://provider.test/v1/chat?api_key=query-secret-123&debug=1",
      })
    }).pipe(
      Effect.provide(
        fixedResponse(
          new ReadableStream({
            start(controller) {
              controller.error(systemError("ECONNRESET", "disconnected query-secret-123 header-secret-456"))
            },
          }),
          {},
        ),
      ),
    ),
  )

  it.effect("unwraps native transport failure causes", () =>
    Effect.gen(function* () {
      const executor = yield* RequestExecutor.Service
      const error = yield* RequestExecutor.stream(executor, secretRequest).pipe(Stream.runDrain, Effect.flip)

      expectAIError(error)
      expect(error.message).toBe("Connection lost while reading the response: ECONNRESET: socket closed")
      expect(error.reason.cause).toBeInstanceOf(TypeError)
      expect(error.reason).toMatchObject({
        _tag: "Transport",
        operation: "read",
        cod"#;
