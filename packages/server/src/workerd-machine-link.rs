//! Rust counterpart of the TypeScript module `romacode/packages/server/src/workerd-machine-link.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Identity } from "@romacode/core/machine/identity"
//   import { Link } from "@romacode/core/machine/link"
//   import { Machines } from "@romacode/core/machine/machines"
//   import { MACHINE_LINK_PATH } from "@romacode/protocol/groups/machine"
//   import { type Cause, Effect, Option, Queue, Schema, Semaphore, Struct } from "effect"
//   import { HttpServerRequest } from "effect/http"
//   import type { CorsOptions } from "./cors"
//   import { CLOSE, MAX_FRAME, MAX_HANDSHAKES, MIN_FRAME, machinesEnabled } from "./handlers/machine"
//   import { RequestSite } from "./request-site"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const TAG: &str = "romacode-machine-link";
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sender {
    pub readyState: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Socket {
    pub binaryType: String,
}
pub type HibernatableSocket = String; // original interface had only unsupported members
pub type PairSocket = String; // original interface had only unsupported members
pub type State = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Options {
    pub state: Option<State>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Hibernation {
    pub webSocketMessage: String /* (socket: HibernatableSocket, message: ArrayBuffer | string) => void */,
    pub webSocketClose: String /* (socket: HibernatableSocket, code: number, reason: string, wasClean: boolean) => void */,
    pub webSocketError: String /* (socket: HibernatableSocket, error: unknown) => void */,
}
pub type PairConstructor = String /* new () => { readonly 0: PairSocket */; // original: type PairConstructor = new () => { readonly 0: PairSocket
pub const make_SOURCE: &str = r#"(options: Options = {}, fixed: Link.Fixed = {}) =>
  Effect.gen(function* () {
    const enabled = yield* machinesEnabled
    const services = yield* Effect.context<Machines.Service | Identity.Service>()
    const scope = yield* Effect.scope
    const handshakes = Semaphore.makeUnsafe(MAX_HANDSHAKES)
    const state = options.state
    const claims = state ? claimsOf(state) : new WeakSet<HibernatableSocket>()
    /** The inbox of every hibernatable socket a link holds, for the Durable Object's methods to hand its messages to. */
    const inboxes = new Map<HibernatableSocket, Inbox>()
    // workerd does not hibernate an object with a timer pending, so one is held while any link here has work in flight:
    // that work lives only in this memory, and a machine woken without it would never hear of it again.
    const busy = new Set<HibernatableSocket>()
    const awake: { timer?: ReturnType<typeof setInterval> } = {}
    const hold = (socket: HibernatableSocket, working: boolean) => {
      if (working) busy.add(socket)
      if (!working) busy.delete(socket)
      if (busy.size > 0 && !awake.timer) awake.timer = setInterval(() => {}, KEEPALIVE)
      if (busy.size === 0 && awake.timer) {
        clearInterval(awake.timer)
        awake.timer = undefined
      }
    }
    yield* Effect.addFinalizer(() =>
      Effect.sync(() => {
        busy.clear()
        clearInterval(awake.timer)
        awake.timer = undefined
      }),
    )
    const hibernating = (socket: Hibernatable ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const serve_SOURCE: &str = r#"(socket: Socket, release: Effect.Effect<unknown>, fixed: Link.Fixed = {}) =>
  Effect.suspend(() => {
    const released = { value: false }
    const once = Effect.suspend(() => {
      if (released.value) return Effect.void
      released.value = true
      return release
    })
    return Effect.gen(function* () {
      const link = yield* Link.serve(yield* carrier(socket), fixed).pipe(Effect.ensuring(once))
      const machines = yield* Machines.Service
      yield* machines.connect(link.machine, link.connection)
    }).pipe(Effect.ensuring(once), Effect.ignore, Effect.scoped)
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const carrier_SOURCE: &str = r#"Effect.fnUntraced(function* (socket: Socket) {
  const held = yield* inbox(socket)
  yield* Effect.acquireRelease(
    Effect.sync(() => {
      // workerd hands binary messages over as Blobs from its 2026 compatibility dates unless told otherwise.
      socket.binaryType = "arraybuffer"
      socket.addEventListener("message", (event) => held.message(event.data))
      socket.addEventListener("close", () => held.end(CLOSE))
      socket.addEventListener("error", () => held.end(CLOSE))
    }),
    () => Effect.sync(() => held.end(CLOSE)),
  )
  return held.carrier
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const isUpgrade_SOURCE: &str = r#"(request: Request, options?: CorsOptions) =>
  request.method === "GET" &&
  request.headers.get("upgrade")?.toLowerCase() === "websocket" &&
  URL.parse(request.url, "http://localhost")?.pathname === MACHINE_LINK_PATH &&
  !RequestSite.rejected(HttpServerRequest.fromWeb(request), options)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The most that may wait unread. workerd cannot stop reading a socket as `ws` can, so a peer that sends faster than the
 * link reads would grow the isolate without end; past this the carrier ends. The bound `WorkerClient.fromWebSocket`
 * keeps, well under an isolate's 128 MB.
 */
const MAX_WAITING = 8 * 1024 * 1024
/** Message too big: the close `ws` gives a message over `MAX_FRAME` on Node. */
const TOO_BIG = 1009
const OPEN = 1
const CLOSING = 2
/** Whether an endpoint may send `code`: one RFC 6455 defines, but not reserved or report-only, or a private one. */
const sendable = (code: number) =>
  (code >= 1000 && code <= 1014 && code !== 1004 && code !== 1005 && code !== 1006) || (code >= 3000 && code <= 4999)

const closeQuietly = (socket: Sender, code: number) => {
  try {
    socket.close(code)
  } catch {}
}

const clearAttachment = (socket: HibernatableSocket) => {
  try {
    socket.serializeAttachment(null)
  } catch {}
}

const readAttachment = (socket: HibernatableSocket) => {
  try {
    return socket.deserializeAttachment()
  } catch {
    return null
  }
}
/** How often the timer that holds a busy Durable Object awake fires. It does nothing: being pending is the point. */
const KEEPALIVE = 25_000

/** The Durable Object WebSocket tag every hibernatable machine link is accepted with. */
/** What every carrier uses of the server half of a workerd `WebSocketPair`. */


/** The server half once `accept()`ed: workerd hands its messages to its listeners. */


/**
 * The server half once a Durable Object's `ctx.acceptWebSocket` took it: workerd hands its messages to the Durable
 * Object's `webSocketMessage`, `webSocketClose` and `webSocketError`, and keeps its attachment while the object
 * hibernates.
 */




/**
 * What hibernation uses of a Durable Object's `ctx` (`DurableObjectState`). With it, a machine link is accepted with
 * `ctx.acceptWebSocket`, so an idle link no longer keeps the object awake, and a wake carries on every link that was
 * past its hello, with no reconnect and nothing on the wire.
 */




/**
 * The Durable Object's WebSocket methods, which the object forwards to: with `State`, a machine link's messages arrive
 * only here. A socket no link holds is closed with 1008.
 */


/** A link's state in a socket's attachment, with its version, so an attachment from another version is not resumed. */
const Attachment = Schema.Struct({ v: Schema.Literal(1), ...Link.Resumable.fields })
const encodeAttachment = Schema.encodeSync(Attachment)
const decodeAttachment = Schema.decodeUnknownOption(Attachment)

/**
 * The sockets some live `make` over each `State` holds. A second `make` over the same state, which a Durable Object that
 * boots twice would make, leaves them alone: two copies of one link's ciphers would encrypt under the same key and
 * nonce. Keyed by state, since a wake brings a new `ctx`, and an instance that hibernated never released its own.
 */
const claimed = new WeakMap<State, WeakSet<HibernatableSocket>>()
const claimsOf = (state: State) => {
  const found = claimed.get(state)
  if (found) return found
  const made = new WeakSet<HibernatableSocket>()
  claimed.set(state, made)
  return made
}

 readonly 1: PairSocket }

// workerd's global, and undefined on every other runtime. The server is typed for Bun, whose globals lack it.
declare const WebSocketPair: PairConstructor | undefined

/**
 * `machine.link` on workerd, where a request becomes a WebSocket only by being answered with a 101 response that holds
 * the client half of a `WebSocketPair`. Effect's web handler would rebuild that response without it, so the Durable
 * Object's handler asks this before the routes, without running anything: a GET upgrade to exactly the link's path gets
 * the effect that answers it, and anything else `undefined`, for the routes to answer as they do on Node. Cross-site
 * browser upgrades from origins `options.cors` does not allow also return `undefined` so `RequestSite.middleware`
 * answers them with 403, matching Node. As on
 * Node, the upgrade takes no password, since the socket carries nothing until the link's handshake has proved a paired
 * key or a valid join secret, and with machines off it gets the 404 of an unknown route.
 *
 * A place is taken before the upgrade and held until the handshake ends; with none free (or once the server's scope has
 * closed) the request is answered 503, as on Node. The request is over once its 101 is returned, so each connection is
 * served on a fiber of the caller's scope, and closing that scope closes every link.
 *
 * Unlike `ws`, workerd's socket can neither ping nor say what waits unsent, so a link here has no idle limit and no limit
 * on what waits behind a slow peer: a peer that is gone is noticed when workerd closes its socket.
 */
 should they be off now, the socket is closed once that is known.
        const link = yield* Link.resume(held.carrier, saved.value, fixed, { persist: held.keeper.persist })
        const machines = yield* Machines.Service
        yield* Effect.raceFirst(
          machines.connect(link.machine, { ...link.connection, busy: held.keeper.busy }),
          Effect.flatMap(enabled, (on) => (on ? Effect.never : Effect.void)),
        )
      }).pipe(Effect.ignore, Effect.scoped, Effect.provide(services), Effect.forkIn(scope, { startImmediately: true }))
    }
    const accept = (pair: { readonly 1: PairSocket }, release: Effect.Effect<unknown>) => {
      if (!state) {
        pair[1].accept()
        return serve(pair[1], release, fixed)
      }
      state.acceptWebSocket(pair[1], [TAG])
      return Effect.gen(function* () {
        const held = yield* hibernating(pair[1])
        const link = yield* Link.serve(held.carrier, fixed, { persist: held.keeper.persist }).pipe(
          Effect.ensuring(release),
        )
        const machines = yield* Machines.Service
        yield* machines.connect(link.machine, { ...link.connection, busy: held.keeper.busy })
      }).pipe(Effect.ens"#;
