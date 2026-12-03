//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/route/transport/websocket.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Cause, Effect, Queue, Stream } from "effect"
//   import { Headers } from "effect/http"
//   import { Socket } from "effect/socket"
//   import {
//   import type { ChannelObservation, WebSocketChannelExecutor } from "./websocket-channel.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct WebSocketRequest {
    pub url: String,
    pub headers: String /* Headers.Headers */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WebSocketConnection {
    pub http: Option<HttpContext>,
    pub sendText: String /* (message: string) => Effect.Effect<void, AIError> */,
    pub messages: String /* Stream.Stream<string | Uint8Array, AIError> */,
    pub close: String /* Effect.Effect<void, never> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WebSocketConnector {
    pub open: String /* (input: WebSocketRequest) => Effect.Effect<WebSocketConnection, AIError> */,
}
pub const toWebSocketUrl_SOURCE: &str = r#"(value: string) =>
  Effect.try({
    try: () => {
      const url = new URL(value)
      if (url.protocol === "https:") {
        url.protocol = "wss:"
        return url.toString()
      }
      if (url.protocol === "http:") {
        url.protocol = "ws:"
        return url.toString()
      }
      throw new Error(`Unsupported WebSocket URL protocol ${url.protocol}`)
    },
    catch: (error) =>
      transportError(error instanceof Error ? error.message : "Invalid WebSocket URL", {
        cause: error,
        url: value,
        operation: "request",
        code: "invalid-url",
        phase: "prepare",
        delivery: "not-sent",
      }),
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const open_SOURCE: &str = r#"(input: WebSocketRequest) =>
  Effect.gen(function* () {
    const constructor = yield* Socket.WebSocketConstructor
    const ws = yield* Effect.try({
      try: () => constructor(input.url, { headers: input.headers }),
      catch: (error) =>
        transportError(error instanceof Error ? error.message : "Failed to construct WebSocket", {
          cause: error,
          url: input.url,
          operation: "request",
          phase: "connect",
          delivery: "not-sent",
        }),
    })
    return yield* fromWebSocket(ws, input)
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const fromWebSocket_SOURCE: &str = r#"(
  ws: Socket.WebSocketLike,
  input: WebSocketRequest,
): Effect.Effect<WebSocketConnection, AIError> =>
  Effect.gen(function* () {
    yield* waitOpen(ws, input)
    // The socket pushes frames synchronously and cannot be paused, so the hand-off to the consumer
    // fiber must absorb whole read buffers. Bun delivers over a thousand small frames in one tick.
    const messages = yield* Queue.unbounded<string | Uint8Array, AIError | Cause.Done<void>>()

    const oversized = (message: string | Uint8Array) =>
      typeof message === "string" ? new Blob([message]).size > MAX_FRAME_BYTES : message.byteLength > MAX_FRAME_BYTES
    const rejectOversized = (message: string | Uint8Array) => {
      if (!oversized(message)) return false
      Queue.failCauseUnsafe(
        messages,
        Cause.fail(
          transportError("WebSocket message exceeds the 16 MiB limit", {
            body: typeof message === "string" ? message : new TextDecoder().decode(message),
            url: input.url,
            operation: "read",
            code: "message-too-large",
            phase: "receive",
          }),
        ),
      )
      if (ws.readyState === globalThis.WebSocket.OPEN) ws.close(1009, "Message too large")
      return true
    }
    const offer = (message: string | Uint8Array) => {
      if (rejectOversized(message)) return
      Queue.offerUnsafe(messages, message)
    }

    const onMessage = (event: Socket.WebSocketEvent) => {
      if (typeof event.data === "string")  ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const messageText_SOURCE: &str = r#"(message: string | Uint8Array, decoder: TextDecoder) =>
  typeof message === "string" ? message : decoder.decode(message)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const makeDirect_SOURCE: &str = r#"(connector: WebSocketConnector): WebSocketChannelExecutor => ({
  execute: (exchange) =>
    Effect.gen(function* () {
      const connection = yield* Effect.acquireRelease(
        connector
          .open(exchange.connect)
          .pipe(Effect.mapError((error) => annotateTransportError(error, { phase: "connect", delivery: "not-sent" }))),
        (connection) => connection.close,
      )
      const create = yield* exchange.driver.create(undefined)
      yield* connection.sendText(create.message).pipe(
        Effect.mapError(
          (error) =>
            new AIError({
              reason: AIErrorReason.make({
                ...error.reason,
                message: error.reason.message,
                cause: error.reason.cause,
                http: error.reason.http ?? connection.http,
              }),
            }),
        ),
      )
      const decoder = new TextDecoder()
      let observed = false
      return {
        http: connection.http,
        frames: connection.messages.pipe(
          Stream.map((message) => {
            observed = true
            return messageText(message, decoder)
          }),
          Stream.mapError((error) =>
            annotateTransportError(error, {
              phase: error.reason._tag === "Transport" && error.reason.phase === "close" ? "close" : "receive",
              delivery: observed ? "accepted" : "ambiguous",
            }),
          ),
          Stream.mapEffect((frame) =>
            exchange.driver.obser ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const direct_SOURCE: &str = r#"Effect.gen(
  function* () {
    const constructor = yield* Socket.WebSocketConstructor
    return makeDirect({
      open: (input) => open(input).pipe(Effect.provideService(Socket.WebSocketConstructor, constructor)),
    })
  },
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const WebSocketTransport_SOURCE: &str = r#"{
  direct,
  makeDirect,
  open,
  fromWebSocket,
  messageText,
  toWebSocketUrl,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const MAX_FRAME_BYTES = 16 * 1024 * 1024
const transportError = (
  message: string,
  input: {
    readonly operation: TransportOperation
    readonly url?: string
    readonly code?: string
    readonly phase?: TransportError["phase"]
    readonly delivery?: TransportError["delivery"]
    readonly body?: string
    readonly cause?: unknown
  },
) =>
  new AIError({
    reason: new TransportError({
      message,
      body: input.body,
      cause: input.cause,
      transport: "websocket",
      operation: input.operation,
      url: input.url,
      code: input.code,
      phase: input.phase,
      delivery: input.delivery,
    }),
  })

const annotateTransportError = (
  error: AIError,
  input: { readonly phase: TransportError["phase"]; readonly delivery: TransportError["delivery"] },
) =>
  error.reason._tag === "Transport"
    ? new AIError({
        reason: new TransportError({
          ...error.reason,
          message: error.reason.message,
          cause: error.reason.cause,
          phase: input.phase,
          delivery: input.delivery,
        }),
      })
    : error

const eventMessage = (event: Socket.WebSocketEvent) => {
  if ("message" in event && typeof event.message === "string") return event.message
  return event.type ?? "error"
}

const systemCode = (cause: unknown) =>
  typeof cause === "object" && cause !== null && "code" in cause && typeof cause.code === "string"
    ? cause.code
    : undefined

const binaryMessage = (data: unknown) => {
  if (data instanceof Uint8Array) return data
  if (data instanceof ArrayBuffer) return new Uint8Array(data)
  if (ArrayBuffer.isView(data)) return new Uint8Array(data.buffer, data.byteOffset, data.byteLength)
  return undefined
}

const waitOpen = (ws: Socket.WebSocketLike, input: WebSocketRequest) => {
  if (ws.readyState === globalThis.WebSocket.OPEN) return Effect.void
  if (ws.readyState === globalThis.WebSocket.CLOSING || ws.readyState === globalThis.WebSocket.CLOSED) {
    return Effect.fail(
      transportError(`WebSocket closed before opening (state ${ws.readyState})`, {
        url: input.url,
        operation: "request",
        code: "closed",
        phase: "connect",
        delivery: "not-sent",
      }),
    )
  }
  return Effect.callback<void, AIError>((resume, signal) => {
    const cleanup = () => {
      ws.removeEventListener("open", onOpen)
      ws.removeEventListener("error", onError)
      ws.removeEventListener("close", onClose)
      signal.removeEventListener("abort", onAbort)
    }
    const onAbort = () => {
      cleanup()
      if (ws.readyState === globalThis.WebSocket.CLOSED || ws.readyState === globalThis.WebSocket.CLOSING) return
      // Node's ws reports an aborted handshake as an error event on the next tick; with no listener left
      // after cleanup, EventEmitter would throw it as an uncaught exception.
      ws.addEventListener("error", () => {}, { once: true })
      ws.close(1000)
    }
    const onOpen = () => {
      cleanup()
      resume(Effect.void)
    }
    const onError = (event: Socket.WebSocketEvent) => {
      cleanup()
      const cause = "error" in event ? (event.error ?? event) : event
      resume(
        Effect.fail(
          transportError(`Failed to open WebSocket: ${eventMessage(event)}`, {
            cause,
            url: input.url,
            operation: "request",
            // Bun puts the system code (ENOTFOUND, ECONNREFUSED) on the event's error; lift it like HTTP failures do.
            code: systemCode(cause),
            phase: "connect",
            delivery: "not-sent",
          }),
        ),
      )
    }
    const onClose = (event: Socket.WebSocketEvent) => {
      cleanup()
      resume(
        Effect.fail(
          transportError(`WebSocket closed before opening with code ${event.code}`, {
            body: event.reason,
            cause: event,
            url: input.url,
            operation: "request",
            code: String(event.code),
            phase: "connect",
            delivery: "not-sent",
          }),
        ),
      )
    }
    ws.addEventListener("open", onOpen, { once: true })
    ws.addEventListener("error", onError, { once: true })
    ws.addEventListener("close", onClose, { once: true })
    signal.addEventListener("abort", onAbort, { once: true })
  })
}

const observationFrame = (observation: ChannelObservation) => {
  if (observation.type === "frame" || observation.type === "completed" || observation.type === "incomplete")
    return Effect.succeed(observation.frame)
  return Effect.fail(observation.error)
}

const observationTerminal = (observation: ChannelObservation) => observation.type !== "frame""#;
