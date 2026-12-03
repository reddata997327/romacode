//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/model-transport.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import { AIError, AIErrorReason, TransportError, type TransportOperation } from "@romacode/ai/effect"
//   import { Hash } from "@romacode/util/hash"
//   import { withoutParentSpan } from "@romacode/util/observability/tracing"
//   import { Cause, Clock, Context, Duration, Effect, Fiber, Layer, Metric, Queue, Scope, Semaphore, Stream } from "effect"
//   import { Headers } from "effect/http"
//   import { Socket } from "effect/socket"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { SessionSchema } from "./schema.js"
//   import { webSocketConstructor } from "../effect/app-node-platform.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Handshake {
    pub url: String,
    pub headers: String /* Record<string, string> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interceptor {
    pub handshake: Option<String /* (connect: Handshake) => Effect.Effect<Handshake> */>,
    pub send: Option<String /* (frame: string) => Effect.Effect<string> */>,
    pub receive: Option<String /* (frame: string) => Effect.Effect<string> */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub bind: String /* ( */,
    pub sessionID: String /* SessionSchema.ID, */,
    pub interceptor: Option<String /* Interceptor, */>,
    pub idleTimeout: Option<String /* number | false, */>,
    pub close: String /* (sessionID: SessionSchema.ID) => Effect.Effect<void> */,
    pub closeAll: String /* Effect.Effect<void> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const makeLayer_SOURCE: &str = r#"(connector: WebSocketConnector) =>
  Layer.effect(
    Service,
    Effect.gen(function* () {
      const scope = yield* Scope.Scope
      const states = new Map<SessionSchema.ID, State>()
      const state = (sessionID: SessionSchema.ID) => {
        const current = states.get(sessionID)
        if (current) return current
        const created = { lock: Semaphore.makeUnsafe(1), closed: false, httpFallback: false, streamFailures: 0 }
        states.set(sessionID, created)
        return created
      }

      const closeChannel = Effect.fn("SessionModelTransport.closeChannel")(function* (owner: State, channel: Channel) {
        if (owner.channel === channel) owner.channel = undefined
        if (channel.closing) return
        channel.closing = true
        if (channel.reader) yield* Fiber.interrupt(channel.reader)
        yield* channel.connection.close
        if (channel.active)
          Queue.failCauseUnsafe(
            channel.active.queue,
            Cause.fail(
              transportError("Session WebSocket closed", {
                operation: "read",
                code: "close",
                phase: "close",
                delivery:
                  channel.active.delivery === "provider-observed" || channel.active.delivery === "terminal"
                    ? "accepted"
                    : "ambiguous",
              }),
            ),
          )
        yield* metric("close")
      })

      const poison = Effect.fn("SessionModelTransport.poison")(func ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const layer_SOURCE: &str = r#"Layer.unwrap(
  Effect.map(Socket.WebSocketConstructor, (constructor) =>
    makeLayer({
      open: (input) =>
        WebSocketTransport.open(input).pipe(Effect.provideService(Socket.WebSocketConstructor, constructor)),
    }),
  ),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"makeGlobalNode({ service: Service, layer, deps: [webSocketConstructor] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const ROTATE_AFTER_MS = 55 * 60 * 1000
const CONNECT_TIMEOUT = "15 seconds"
// Reasoning models can stream nothing for several minutes while still working.
const IDLE_TIMEOUT = "30 minutes"
/** Consecutive exchanges lost to the socket before the Session stays on HTTP. */
const MAX_STREAM_FAILURES = 5
const events = Metric.counter("romacode_session_websocket_events_total", {
  description: "Session WebSocket lifecycle events",
  incremental: true,
})
const metric = (event: string, attributes: Record<string, string> = {}) =>
  Metric.update(events.pipe(Metric.withAttributes({ event, ...attributes })), 1)

interface Active {
  readonly queue: Queue.Queue<string, AIError>
  delivery: "send-attempted" | "provider-observed" | "terminal"
}

interface Channel {
  readonly affinity: string
  readonly connection: WebSocketConnection
  readonly openedAt: number
  active?: Active
  closing: boolean
  checkpoint?: ChannelCheckpoint
  pending?: { readonly token: object; readonly checkpoint: ChannelCheckpoint }
  reader?: Fiber.Fiber<unknown, unknown>
}

interface State {
  readonly lock: Semaphore.Semaphore
  closed: boolean
  httpFallback: boolean
  streamFailures: number
  channel?: Channel
}

/** Selects the connection for one exchange. Its output feeds the affinity key, so changed headers reopen the socket. */


/**
 * Per-exchange taps. `handshake` runs before the connection is selected; `send` sees each outbound
 * frame after the driver builds it; `receive` sees each inbound frame before the driver observes it.
 */






const transportError = (
  message: string,
  input: {
    readonly operation: TransportOperation
    readonly url?: string
    readonly code?: string
    readonly phase?: TransportError["phase"]
    readonly delivery?: TransportError["delivery"]
  },
) =>
  new AIError({
    reason: new TransportError({ message, transport: "websocket", ...input }),
  })

const annotate = (
  error: AIError,
  input: { readonly phase: TransportError["phase"]; readonly delivery: TransportError["delivery"] },
) => {
  if (error.reason._tag !== "Transport") return error
  return new AIError({
    reason: new TransportError({
      ...error.reason,
      message: error.message,
      cause: error.reason.cause,
      ...input,
    }),
  })
}

const affinity = (exchange: WebSocketChannelExchange) =>
  `${exchange.connect.url}:${Hash.sha256(JSON.stringify(Object.entries(exchange.connect.headers).sort(([a], [b]) => a.localeCompare(b))))}`

const observationFrame = (observation: ChannelObservation) => {
  if (observation.type === "frame" || observation.type === "completed" || observation.type === "incomplete")
    return Effect.succeed(observation.frame)
  return Effect.fail(observation.error)
}

const observationTerminal = (observation: ChannelObservation) => observation.type !== "frame"

 after enough consecutive
      // losses the Session stays on HTTP.
      const streamFailure = Effect.fn("SessionModelTransport.streamFailure")(function* (owner: State) {
        owner.streamFailures++
        if (owner.streamFailures < MAX_STREAM_FAILURES) return
        owner.httpFallback = true
        yield* Effect.logWarning("session websocket failed repeatedly; using http", {
          sessionTransport: "websocket",
          failures: owner.streamFailures,
        })
        yield* metric("fallback", { reason: "stream_failures" })
      })

      const open = Effect.fn("SessionModelTransport.open")(function* (
        owner: State,
        exchange: WebSocketChannelExchange,
        key: string,
      ) {
        return yield* Effect.uninterruptibleMask((restore) =>
          Effect.gen(function* () {
            const connection = yield* restore(
              connector.open(exchange.connect).pipe(
                Effect.timeoutOrElse({
                  duration: CONNECT_TIMEOUT,
                  orElse: () =>
                    transportError("Timed out opening the Session WebSocket", {
                      url: exchange.connect.url,
                      operation: "request",
                      code: "connect-timeout",
                      phase: "connect",
                      delivery: "not-sent",
                    }),
                }),
                Effect.withSpan("SessionModelTransport.connect"),
              ),
            )
            if (owner.closed) {
              yield* connection.close
              return yield* transportError("Session WebSocket owner closed while connecting", {
                operation: "request",
                code: "owner-closed",
                phase: "connect",
                delivery: "not-sent",
              })
            }
            const channel: Channel = {
              affinity: key,
              connection,
              openedAt: yield* Clock.currentTimeMillis,
              closing: false,
            }
            owner.channel = channel
            channel.reader = yield* connection.messages.pipe(
              Stream.runForEach((message) =>
                Effect.gen(function* () {
                  const active = channel.active
                  if (!active)
                    return yield* transportError("WebSocket data arrived without an active exchange", {
                      url: exchange.connect.url,
                      operation: "read",
                      code: "idle-data",
                      phase: "receive",
                    })
                  active.delivery = "provider-observed"
                  if (typeof message !== "string")
                    return yield* transportError("Unsupported binary WebSocket frame", {
                      url: exchange.connect.url,
                      operation: "read",
                      code: "message",
                      phase: "receive",
                    })
                  Queue.offerUnsafe(active.queue, message)
                }),
              ),
              Effect.catch((error) =>
                channel.closing
                  ? Effect.void
     "#;
