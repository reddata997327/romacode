//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/machine.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { NodeHttpServerRequest } from "@effect/platform-node"
//   import { type WebSocket, WebSocketServer } from "@effect/platform-node-shared/NodeWS"
//   import { App } from "@romacode/core/app"
//   import { Config } from "@romacode/core/config"
//   import { Environment } from "@romacode/core/environment/index"
//   import { Flag } from "@romacode/core/flag"
//   import { Location } from "@romacode/core/location"
//   import { LocationServiceMap } from "@romacode/core/location-services"
//   import { describeRefusal } from "@romacode/core/machine/driver"
//   import { Frames } from "@romacode/core/machine/frames"
//   import { Identity } from "@romacode/core/machine/identity"
//   import { Iroh } from "@romacode/core/machine/iroh"
//   import { Join } from "@romacode/core/machine/join"
//   import { Link } from "@romacode/core/machine/link"
//   import { Machines } from "@romacode/core/machine/machines"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import {
//   import { isWebSocketUpgrade } from "@romacode/protocol/groups/machine"
//   import type { Machine } from "@romacode/schema/machine"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { Global } from "@romacode/util/global"
//   import { Clock, Context, Effect, Latch, Layer, Option, Schema, Scope, Semaphore } from "effect"
//   import { HttpMiddleware, type HttpServerRequest, HttpServerResponse } from "effect/http"
//   import { HttpApiSchema } from "effect/http-api"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const MAX_HANDSHAKES: i64 = 32;
pub const MAX_FRAME_SOURCE: &str = r#"Frames.MAX_FRAME"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MIN_FRAME_SOURCE: &str = r#"Frames.MIN_FRAME"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const CLOSE: i64 = 1008;
pub const Watch_SOURCE: &str = r#"Context.Reference<(sockets: WebSocketServer) => void>("@romacode/MachineLink/Watch", {
  defaultValue: () => () => {},
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const machinesEnabled_SOURCE: &str = r#"Effect.gen(function* () {
  const flag = Option.getOrUndefined(yield* Effect.serviceOption(MachinesFlag.Service))
  if (flag) return flag.enabled
  return yield* baseConfigMachinesEnabled
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const upgrade_SOURCE: &str = r#"(sockets: WebSocketServer, request: IncomingMessage) =>
  Effect.acquireRelease(
    Effect.callback<WebSocket, Link.Closed>((resume) => {
      // `ws` answers a handshake it refuses itself and never calls back: the connection closing is all there is.
      const refused = () => resume(Effect.fail(new Link.Closed()))
      if (request.socket.destroyed) return refused()
      request.socket.once("close", refused)
      // No head: the bytes that arrived with the request are not kept for a route, and a WebSocket client sends none
      // until it has read the 101. One that did would lose them, and the link's handshake would run out of time.
      sockets.handleUpgrade(request, request.socket, Buffer.alloc(0), (socket) => {
        request.socket.off("close", refused)
        // The reader stops reading on the bytes that wait, and frames of none would wait without end. This hears a
        // message before the reader does and drops the connection on one too short to be a frame, so the reader is
        // handed that one and nothing after it.
        socket.on("message", (data) => {
          if ([data].flat().reduce((bytes, part) => bytes + part.byteLength, 0) < MIN_FRAME) drop(socket)
        })
        resume(Effect.succeed(socket))
      })
    }),
    (socket) =>
      Effect.gen(function* () {
        const gone = Effect.callback<void>((resume) => {
          if (socket.readyState === socket.CLOSED) return resume(Effect.void)
          socket.once("close", () => resume( ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Transport {
    pub bufferedAmount: f64,
    pub isPaused: bool,
}
pub const carrier_SOURCE: &str = r#"(reader: Socket.Reader, transport: Transport): Link.Carrier => {
  const waiting: Array<Uint8Array | string> = []
  return {
    describe: () => ({ type: "websocket" }),
    send: (message) =>
      Effect.gen(function* () {
        const taken = Latch.makeUnsafe()
        transport.send(message, () => taken.openUnsafe())
        while (true) {
          const held = transport.bufferedAmount
          if (Option.isSome(yield* Effect.timeoutOption(taken.await, STALL))) return
          // A close frame would wait behind what the peer is not reading. The reader sees this as the socket closing.
          if (transport.bufferedAmount >= held) return transport.terminate()
        }
      }),
    receive: Effect.gen(function* () {
      if (waiting.length === 0) {
        const read = yield* reader.pull
        if (read.reduce((bytes, message) => bytes + message.length, 0) > MAX_WAITING) return yield* new Link.Closed()
        waiting.push(...read)
      }
      const message = waiting.shift()
      if (message === undefined || typeof message === "string") return yield* new Link.Closed()
      return message
    }).pipe(Effect.mapError(() => new Link.Closed())),
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const keepalive_SOURCE: &str = r#"(transport: Transport) =>
  Effect.gen(function* () {
    const interval = { heard: true, paused: false }
    const heard = () => {
      interval.heard = true
    }
    const events = ["pong", "ping", "message"] as const
    events.forEach((event) => transport.on(event, heard))
    yield* Effect.addFinalizer(() => Effect.sync(() => events.forEach((event) => transport.off(event, heard))))
    while (interval.heard || interval.paused || transport.isPaused) {
      interval.heard = false
      interval.paused = transport.isPaused
      transport.ping()
      yield* Effect.sleep(PING)
    }
    transport.terminate()
  }).pipe(Effect.scoped)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const makeMachineLink_SOURCE: &str = r#"Effect.gen(function* () {
  const enabled = yield* machinesEnabled
  const services = yield* Effect.context<Machines.Service | Identity.Service>()
  const handshakes = Semaphore.makeUnsafe(MAX_HANDSHAKES)
  const scope = yield* Effect.scope
  const watch = yield* Watch
  // The endpoint's own `ws` server. The socket Effect makes of an upgraded request cannot say what waits unsent, ping
  // or drop the connection, and the server behind it takes messages of 100 MiB. This one refuses a message over
  // `MAX_FRAME` before it is buffered, which `ws` closes with 1009.
  //
  // It is made for the first request that gets past every check below, as Effect's HTTP server makes its own, and not
  // with the routes: those are also built where there is no Node, whose `ws` has no server, and no request there
  // gets that far.
  //
  // The routes' scope closes as the server begins to stop, and stopping waits on no peer: every link is sent the close,
  // `ws` refuses any upgrade from here on, and what is still connected after `STOPPING` is dropped. Left open, one
  // link would hold the server for the twenty seconds it gives open connections.
  const server = yield* Effect.cached(
    Effect.acquireRelease(
      Effect.sync(() => {
        const sockets = new WebSocketServer({ noServer: true, maxPayload: MAX_FRAME })
        watch(sockets)
        return sockets
      }),
      (sockets) =>
        Effect.gen(function* () {
          sockets.clients.forEach((socket) => socket.close( ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const makeMachine_SOURCE: &str = r#"Effect.gen(function* () {
  const enabled = yield* machinesEnabled
  const machines = yield* Machines.Service
  const requireEnabled = Effect.gen(function* () {
    if (yield* enabled) return
    return yield* new ForbiddenError({ message: "Machines are disabled"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Handshakes in progress across the server: what strangers can hold open at once, each for at most ten seconds. */
/** Noise's largest message, so nothing longer is ever a frame. */
/** Noise's authentication tag, which every frame ends with, so nothing shorter is ever a frame. */
/**
 * The most that may wait unread. The link holds at most the one message it is reassembling, so a message's worth
 * waiting behind that means the socket is not holding the peer back, and the carrier ends rather than keep it.
 */
const MAX_WAITING = Frames.MAX_MESSAGE
/** How long a send waits on a peer that takes none of what the socket already holds. */
const STALL = "60 seconds"
/** How often a served link is pinged. A peer not heard from since the last ping is gone, so within two of these. */
const PING = "30 seconds"
/** How long a machine that got past the handshake has to answer the home's close before its connection is dropped. */
const CLOSING = "5 seconds"
/** How long a stopping server gives every link at once to answer the close, so no peer can keep it from stopping. */
const STOPPING = "1 second"
/**
 * Policy violation, the code RFC 6455 gives for hiding the reason. Every close the home makes carries it and no
 * reason: a refused handshake, a bad frame, a removed machine and a shutdown look the same.
 */
/**
 * Only for tests, as `Link.Fixed` is: called with the endpoint's `ws` server when it is made, so a test can count its
 * clients and watch a socket from the home's side. Production never sets it.
 */
const baseConfigMachinesEnabled = Effect.gen(function* () {
  const global = yield* Global.Service
  const locations = yield* LocationServiceMap.Service
  return Flag.enabled("machines").pipe(
    Effect.provide(locations.get(Location.Ref.make({ directory: AbsolutePath.make(global.config) }))),
    Effect.orElseSucceed(() => false),
  )
})

/**
 * Server-level `machines` flag provider. Defaults to reading `Flag.enabled("machines")` from the server's base
 * configuration Location; workerd replaces it with `MachinesFlag.inline` so waking a Durable Object with hibernated
 * machine sockets never boots a Location or arms `LocationActivity`'s sweep timer.
 */
export namespace MachinesFlag {
  export interface Interface {
    readonly enabled: Effect.Effect<boolean>
  }

  export class Service extends Context.Service<Service, Interface>()("@romacode/MachineLink/MachinesFlag") {}

  export const node = makeGlobalNode({
    service: Service,
    layer: Layer.effect(
      Service,
      Effect.map(baseConfigMachinesEnabled, (enabled) => Service.of({ enabled })),
    ),
    deps: [Global.node, LocationServiceMap.node],
  })

  export const inline = (content?: string) =>
    makeGlobalNode({
      service: Service,
      layer: Layer.effect(
        Service,
        Effect.gen(function* () {
          const app = yield* App.Service
          const document = content !== undefined ? Config.parseInline(content) : Option.none()
          const entries = Option.isSome(document) ? [document.value] : []
          return Service.of({
            enabled: Effect.map(
              Flag.Overrides,
              (overrides) => Flag.resolve({ entries, channel: app.channel, overrides }).machines.enabled,
            ),
          })
        }),
      ),
      deps: [App.node],
    })
}

/** Whether the `machines` flag is on in the server's base configuration, where the video routes read theirs. */
/** Sends the close and drops the connection at once, without the time a machine has to answer it. */
const drop = (socket: WebSocket) => {
  socket.close(CLOSE)
  socket.terminate()
}

/**
 * Upgrades a request the HTTP server took off its parser, on the endpoint's own `ws` server, and gives its `ws` socket
 * for the scope. Closing the scope sends the close and waits until the connection is gone, dropping it if the peer has
 * not answered within `CLOSING`: the HTTP response the route returns afterwards must find nothing to be written to.
 */
/** What the carrier and the keepalive use of a `ws` socket. */


/**
 * A `ws` socket as the link's carrier, read through Effect's reader. A text message ends it like a closed socket, before
 * anything is decrypted: the caller closes the socket. Inbound memory is bounded by the socket: `ws` refuses a message
 * over `MAX_FRAME` before buffering it, `upgrade` drops the connection on one under `MIN_FRAME`, and the reader stops
 * reading once 64 KiB waits, so what is held is that and what one read of the connection brings, and a read that still
 * brings more than `MAX_WAITING` ends the carrier. `send` returns once the socket has taken the message, so the link's
 * one writer never has more than a frame waiting behind a slow peer, and it drops a socket that takes nothing at all
 * for `STALL`.
 */
/**
 * The idle limit of a served link: pings the peer every `PING` and drops the connection once a whole interval passes
 * with nothing from it. Its answer counts, and so does anything else it sent. While reading is paused none of that can
 * be seen, so an interval is held against the peer only if reading was paused at neither end of it. That covers a
 * pause in between as well: reading pauses on a message, and a message is the peer heard.
 */
/**
 * `machine.link` in the `server.experimental` group: the WebSocket where a machine's link lands. Anyone who can reach
 * the server can open it, and only the link's handshake gets past it. One scope per connection holds the socket and the
 * link's fibers, and closing it is the only way a connection ends, whatever ended it. The first request shaped like a
 * link upgrade reads the flag from the server's base configuration, which loads that configuration once even when the
 * flag is off; only a GET WebSocket upgrade to exactly this path does.
 */
 the
    // socket Effect would make of it is not used.
    if (
      !(incoming instanceof IncomingMessage) ||
      !isWebSocketUpgrade(request) ||
      Option.isNone(yield* Effect.option(r"#;
