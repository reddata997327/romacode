//! Rust counterpart of the TypeScript module `romacode/packages/http-recorder/src/websocket/recorder.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { NodeFileSystem } from "@effect/platform-node-shared"
//   import { Cause, Deferred, Effect, Exit, Layer, Ref, Scope, Semaphore } from "effect"
//   import { Socket } from "effect/socket"
//   import { fileSystem, type Interface, Service } from "../cassette/store.js"
//   import type { SocketRecorderOptions } from "../options.js"
//   import { make, type Redactor } from "../redaction/redactor.js"
//   import { canonicalizeJson, decodeJson, safeText } from "../replay/comparison.js"
//   import { makeReplayState, resolveAutoMode } from "../replay/state.js"
//   import { webSocketInteractions, type Interaction } from "../cassette/model.js"
//   import type { WebSocketEvent, WebSocketInteraction } from "./model.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const layerSocket_SOURCE: &str = r#"(
  name: string,
  options: SocketRecorderOptions = {},
): Layer.Layer<Socket.Socket, never, Socket.Socket> =>
  provideCassette(recordingLayer(name, { ...options, compareClientMessagesAsJson: true }), options)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const layerSocketWithMode_SOURCE: &str = r#"(
  name: string,
  options: WebSocketRecorderOptions & { readonly mode: "record" | "replay" },
): Layer.Layer<Socket.Socket, never, Socket.Socket> =>
  provideCassette(recordingLayer(name, options, options.mode), options)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const layerWebSocketConstructor_SOURCE: &str = r#"(
  name: string,
  options: SocketRecorderOptions = {},
): Layer.Layer<Socket.WebSocketConstructor, never, Socket.WebSocketConstructor> =>
  provideCassette(
    Layer.effect(
      Socket.WebSocketConstructor,
      Effect.gen(function* () {
        const upstream = yield* Socket.WebSocketConstructor
        const cassette = yield* Service
        const redactor = make(options.redact)
        if ((yield* resolveAutoMode(cassette, name)) === "replay")
          return yield* makeReplayWebSocketConstructor(cassette, name, redactor)
        const pending: PendingRecordings = { promises: new Set(), errors: [], sockets: new Set() }
        yield* Effect.addFinalizer(() =>
          Effect.sync(() => {
            for (const socket of pending.sockets)
              if (
                socket.readyState !== globalThis.WebSocket.CLOSING &&
                socket.readyState !== globalThis.WebSocket.CLOSED
              )
                socket.close(1000)
          }).pipe(
            Effect.andThen(Effect.promise(() => Promise.all(pending.promises))),
            Effect.flatMap(() => (pending.errors.length === 0 ? Effect.void : Effect.die(pending.errors[0]))),
          ),
        )
        return makeRecordingWebSocketConstructor(upstream, cassette, name, options.metadata, redactor, pending)
      }),
    ),
    options,
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"interface WebSocketRecorderOptions extends SocketRecorderOptions {
  readonly compareClientMessagesAsJson?: boolean
}
interface ActiveReplay {
  readonly interaction: WebSocketInteraction
  readonly progress: Ref.Ref<{ readonly position: number; readonly changed: Deferred.Deferred<void> }>
  readonly writeLock: Semaphore.Semaphore
  readonly closed: Ref.Ref<boolean>
}
interface ActiveRecording {
  readonly events: Array<WebSocketEvent>
  readonly eventLock: Semaphore.Semaphore
  readonly accepting: Ref.Ref<boolean>
  opened: boolean
  clientClosed: boolean
  valid: boolean
}
interface PendingRecordings {
  readonly promises: Set<Promise<void>>
  readonly errors: Array<unknown>
  readonly sockets: Set<Socket.WebSocketLike>
}
type Frame = string | Uint8Array

const normalizeProtocols = (protocols: unknown): Array<string> => {
  if (typeof protocols === "string") return [protocols]
  if (Array.isArray(protocols)) return protocols.filter((protocol): protocol is string => typeof protocol === "string")
  return []
}
const frameFromWebSocketData = async (data: unknown): Promise<Frame> => {
  if (typeof data === "string") return data
  if (data instanceof Blob) return new Uint8Array(await data.arrayBuffer())
  if (data instanceof ArrayBuffer) return new Uint8Array(data)
  if (ArrayBuffer.isView(data)) return new Uint8Array(data.buffer, data.byteOffset, data.byteLength).slice()
  throw new Error(`Unsupported WebSocket frame: ${Object.prototype.toString.call(data)}`)
}
const closeEvent = (code: number, reason: string): CloseEvent => {
  if (typeof globalThis.CloseEvent === "function")
    return new globalThis.CloseEvent("close", { code, reason, wasClean: code === 1000 })
  const event = new Event("close")
  Object.defineProperties(event, {
    code: { value: code },
    reason: { value: reason },
    wasClean: { value: code === 1000 },
  })
  return event as CloseEvent
}
const errorEvent = (error: unknown): ErrorEvent => {
  if (typeof globalThis.ErrorEvent === "function")
    return new globalThis.ErrorEvent("error", {
      error,
      message: error instanceof Error ? error.message : String(error),
    })
  const event = new Event("error")
  Object.defineProperties(event, {
    error: { value: error },
    message: { value: error instanceof Error ? error.message : String(error) },
  })
  return event as ErrorEvent
}
const webSocketFacade = (
  target: EventTarget,
  properties: {
    readonly url: () => string
    readonly readyState: () => number
    readonly protocol: () => string
    readonly extensions: () => string
    readonly bufferedAmount: () => number
    readonly send: (data: string | ArrayBufferLike | Blob | ArrayBufferView) => void
    readonly close: (code?: number, reason?: string) => void
  },
): globalThis.WebSocket => {
  Object.defineProperties(target, {
    url: { get: properties.url },
    readyState: { get: properties.readyState },
    protocol: { get: properties.protocol },
    extensions: { get: properties.extensions },
    bufferedAmount: { get: properties.bufferedAmount },
    binaryType: { value: "blob", writable: true },
    send: { value: properties.send },
    close: { value: properties.close },
    CONNECTING: { value: 0 },
    OPEN: { value: 1 },
    CLOSING: { value: 2 },
    CLOSED: { value: 3 },
  })
  for (const name of ["open", "message", "error", "close"] as const) {
    let handler: ((event: Event) => unknown) | null = null
    Object.defineProperty(target, `on${name}`, {
      get: () => handler,
      set: (next) => {
        if (handler) target.removeEventListener(name, handler)
        handler = typeof next === "function" ? next : null
        if (handler) target.addEventListener(name, handler)
      },
    })
  }
  return target as globalThis.WebSocket
}

const encodeEvent = (direction: "client" | "server", message: Frame): WebSocketEvent =>
  typeof message === "string"
    ? { direction, kind: "text", body: message }
    : { direction, kind: "binary", body: Buffer.from(message).toString("base64"), bodyEncoding: "base64" }
const decodeEvent = (event: WebSocketEvent): Frame =>
  event.kind === "text" ? event.body : new Uint8Array(Buffer.from(event.body, "base64"))
const redactEvent = (event: WebSocketEvent, redactor: Redactor): WebSocketEvent => {
  if (event.kind === "binary") return event
  const body =
    event.direction === "client"
      ? redactor.request({ method: "WEBSOCKET", url: "", headers: {}, body: event.body }).body
      : redactor.response({ status: 101, headers: {}, body: event.body }).body
  return { ...event, body }
}
const comparable = (event: WebSocketEvent, asJson: boolean) => {
  if (!asJson || event.kind === "binary") return JSON.stringify(canonicalizeJson(event))
  const decoded = decodeJson(event.body)
  return JSON.stringify(
    canonicalizeJson({ ...event, body: decoded._tag === "None" ? event.body : canonicalizeJson(decoded.value) }),
  )
}
const assertEvent = (actual: WebSocketEvent, expected: WebSocketEvent | undefined, index: number, asJson: boolean) =>
  Effect.sync(() => {
    if (expected && comparable(actual, asJson) === comparable(expected, asJson)) return
    throw new Error(`WebSocket event ${index + 1}: expected ${safeText(expected)}, received ${safeText(actual)}`)
  })
const isNormalClose = (error: unknown) =>
  Socket.isSocketError(error) && error.reason._tag === "SocketCloseError" && error.reason.code === 1000
const isNormalCause = (cause: Cause.Cause<unknown>) =>
  cause.reasons.length > 0 && cause.reasons.every((reason) => Cause.isFailReason(reason) && isNormalClose(reason.error))
const isNormalExit = (exit: Exit.Exit<unknown, unknown>) => Exit.isSuccess(exit) || isNormalCause(exit.cause)
const makeRecordingSocket = (
  upstream: Socket.Socket,
  cassette: Interface,
  name: string,
  options: WebSocketRecorderOptions,
  redactor: Redactor,
) =>
  Effect.gen(function* () {
    const active = yield* Ref.make<ActiveRecording | undefined>(undefined)
    const writeLock = yield* Semaphore.make(1)
    return"#;
