//! Rust counterpart of the TypeScript module `romacode/packages/core/src/machine/worker-client.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Cause, Deferred, Effect, Queue, Result, Sink, Stream } from "effect"
//   import { Environment } from "../environment/index.js"
//   import type { Workspace } from "../workspace.js"
//   import { Frames } from "./frames.js"
//   import { Machine } from "./index.js"
//   import { Link } from "./link.js"
//   import type { ToWorker } from "./wire.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const encodeStdioFrame_SOURCE: &str = r#"(payload: Uint8Array): Result.Result<Uint8Array, Link.Refused> => {
  if (payload.byteLength === 0 || payload.byteLength > Frames.MAX_MESSAGE) return Result.fail(new Link.Refused())
  const frame = new Uint8Array(HEADER_BYTES + payload.byteLength)
  new DataView(frame.buffer, frame.byteOffset, HEADER_BYTES).setUint32(0, payload.byteLength, false)
  frame.set(payload, HEADER_BYTES)
  return Result.succeed(frame)
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const createStdioFrameDecoder_SOURCE: &str = r#"() => {
  const header = new Uint8Array(HEADER_BYTES)
  const view = new DataView(header.buffer)
  let payload: Uint8Array | undefined
  let written = 0

  return {
    push: (chunk: Uint8Array): Result.Result<ReadonlyArray<Uint8Array>, Link.Refused> => {
      const frames: Uint8Array[] = []
      let offset = 0
      while (offset < chunk.byteLength) {
        const target = payload ?? header
        const take = Math.min(target.byteLength - written, chunk.byteLength - offset)
        target.set(chunk.subarray(offset, offset + take), written)
        written += take
        offset += take
        if (written < target.byteLength) break
        written = 0
        if (!payload) {
          const length = view.getUint32(0, false)
          if (length === 0 || length > Frames.MAX_MESSAGE) return Result.fail(new Link.Refused())
          payload = new Uint8Array(length)
          continue
        }
        frames.push(payload)
        payload = undefined
      }
      return Result.succeed(frames)
    },
    hasPartial: () => written > 0 || payload !== undefined,
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const fromConnection_SOURCE: &str = r#"Effect.fn("WorkerClient.fromConnection")(function* (
  id: Environment.ID,
  connection: Machine.Connection,
  existing?: Machine.Interface,
) {
  const machine = existing ?? Machine.make(id)
  if (!existing) {
    yield* Effect.addFinalizer(() =>
      Effect.sync(() => machine.close(new Machine.NotSent({ machine: id, offline: { _tag: "Disconnected" } }))),
    )
  }
  yield* Effect.forkScoped(machine.connect(connection), { startImmediately: true })
  return {
    spawner: machine.environment.spawner,
    ...(machine.environment.spawnToFile ? { spawnToFile: machine.environment.spawnToFile } : {}),
    overrides: machine.environment.files,
    // The machine this connection's hello describes. Home follows the machine's newest connection, failing offline.
    options: { ...Machine.rules(connection.hello), home: machine.environment.home },
  } satisfies Environment.Driver
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WebSocketLike {
    pub readyState: f64,
    pub binaryType: Option<String>,
}
pub const fromWebSocket_SOURCE: &str = r#"Effect.fn("WorkerClient.fromWebSocket")(function* (socket: WebSocketLike) {
  if (socket.readyState >= 2) return yield* new Link.Closed()
  const inbound = yield* Queue.unbounded<Uint8Array, Cause.Done>()
  const opened = yield* Deferred.make<void, Link.Closed>()
  let queuedBytes = 0

  const onOpen = () => {
    Deferred.doneUnsafe(opened, Effect.void)
  }

  const onMessage = (event: { readonly data: unknown }) => {
    const bytes = toBytes(event.data)
    if (
      !bytes ||
      bytes.byteLength < Frames.MIN_FRAME ||
      bytes.byteLength > Frames.MAX_FRAME ||
      queuedBytes + bytes.byteLength > MAX_WEBSOCKET_WAITING
    ) {
      close(POLICY_CLOSE)
      return
    }
    queuedBytes += bytes.byteLength
    Queue.offerUnsafe(inbound, bytes)
  }

  const onClose = () => {
    close()
  }

  const close = (code?: number) => {
    socket.removeEventListener?.("open", onOpen)
    socket.removeEventListener?.("message", onMessage)
    socket.removeEventListener?.("error", onClose)
    socket.removeEventListener?.("close", onClose)
    Queue.endUnsafe(inbound)
    Deferred.doneUnsafe(opened, Effect.fail(new Link.Closed()))
    if (socket.readyState < 2) socket.close(code)
  }

  yield* Effect.acquireRelease(
    Effect.sync(() => {
      if (socket.readyState >= 2) return close()
      if ("binaryType" in socket) socket.binaryType = "arraybuffer"
      socket.addEventListener("message", onMessage)
      socket.addEventListener("error", onClose)
      socket.addEventLis ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const dial_SOURCE: &str = r#"Effect.fn("WorkerClient.dial")(function* (
  id: Environment.ID | Workspace.ID,
  carrier: Link.Carrier,
  options: { readonly peerKey: Uint8Array"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StdioPipe {
    pub stdin: String /* Sink.Sink<void, Uint8Array, unknown, unknown> */,
    pub stdout: String /* Stream.Stream<Uint8Array, unknown> */,
}
pub const stdio_SOURCE: &str = r#"Effect.fn("WorkerClient.stdio")(function* (
  id: Environment.ID | Workspace.ID,
  io: StdioPipe,
  existing?: Machine.Interface,
) {
  const environmentID = Environment.ID.make(id)
  const pull = yield* Stream.toPull(decodeStdioFrames(io.stdout))
  const first = yield* pull.pipe(
    Effect.flatMap((batch) => {
      const parsed = Link.parseHello(batch[0])
      if (parsed._tag === "Accepted") return Effect.succeed({ hello: parsed.hello, rest: batch.slice(1) })
      return Link.logRefusal(environmentID, parsed.reason).pipe(Effect.andThen(Effect.fail(new Link.Refused())))
    }),
    Effect.timeout(HELLO_DEADLINE),
    Effect.catchCause(() => Effect.fail(new Link.Refused())),
  )

  const outbox = yield* Queue.unbounded<ToWorker, Cause.Done>()
  const ended = yield* Deferred.make<void>()
  const end = Effect.andThen(Deferred.succeed(ended, undefined), Queue.end(outbox))
  yield* Effect.addFinalizer(() => end)

  const outbound = Stream.fromQueue(outbox).pipe(
    Stream.mapEffect((message) =>
      Effect.flatMap(Link.workerCodec.encode(message), (bytes) => Effect.fromResult(encodeStdioFrame(bytes))),
    ),
  )
  yield* Effect.forkScoped(Stream.run(outbound, io.stdin).pipe(Effect.ignore, Effect.ensuring(end)), {
    startImmediately: true,
  })

  const messages = Stream.suspend(() =>
    Deferred.isDoneUnsafe(ended)
      ? Stream.empty
      : Stream.fromPull(Effect.succeed(pull)).pipe(
          Stream.prepend(first.rest),
          Stream.mapEffect((bytes) =>
          ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const HELLO_DEADLINE = "10 seconds"
const HEADER_BYTES = 4
/** Cap unread inbound WebSocket bytes well below Cloudflare workerd's 128 MB isolate limit. */
const MAX_WEBSOCKET_WAITING = 8 * 1024 * 1024
const NORMAL_CLOSE = 1000
/** Custom WHATWG-valid close code (3000–4999) so standard WebSocket implementations (Node, Bun, workerd) accept it. */
const POLICY_CLOSE = 4008

/** Encodes a single UTF-8 JSON payload with a 4-byte big-endian uint32 length prefix for `romacode-worker stdio`. */
/**
 * O(N) incremental parser for 4-byte big-endian uint32 length-prefixed `romacode-worker stdio` frames.
 * Reads each 4-byte header into a fixed buffer, allocates each payload once, and slices chunks via `subarray`.
 */
const decodeStdioFrames = (stdout: Stream.Stream<Uint8Array, unknown>): Stream.Stream<Uint8Array, Link.Refused> =>
  Stream.suspend(() => {
    const decoder = createStdioFrameDecoder()
    return stdout.pipe(
      Stream.mapError(() => new Link.Refused()),
      Stream.flatMap((chunk) => Stream.fromArrayEffect(Effect.fromResult(decoder.push(chunk)))),
      Stream.concat(Stream.suspend(() => (decoder.hasPartial() ? Stream.fail(new Link.Refused()) : Stream.empty))),
    )
  })

/**
 * Adapts a live `Machine.Connection` into a scoped `Environment.Driver`, reusing the worker wire protocol's
 * 8 symlink-safe file operations and streaming process spawner for any pull-mode or pipe-mode target.
 *
 * Pass an existing `machine` to keep running processes tracked across reconnects (closing the scope ends only
 * this connection); omit it for a single-connection driver whose scope owns and closes the machine.
 */
/**
 * Structural subset of standard WebSocket (DOM, Bun, Node, and Cloudflare Workers `workerd`, including
 * already-open `fetch`-upgraded sockets after `accept()`).
 */


const toBytes = (data: unknown): Uint8Array | undefined => {
  if (data instanceof ArrayBuffer) return new Uint8Array(data)
  if (ArrayBuffer.isView(data)) return new Uint8Array(data.buffer, data.byteOffset, data.byteLength)
  return undefined
}

/**
 * Adapts a standard or Cloudflare Workers WebSocket into a scoped binary `Link.Carrier` for `WorkerClient.dial`.
 *
 * Accepts sockets that are still `CONNECTING` (waits interruptibly for `open`) or already `OPEN` (such as a
 * Cloudflare `fetch` WebSocket after `accept()` — call `fromWebSocket` immediately after `accept()` with no `await`
 * in between so the worker's first handshake message is not missed). Rejects text or oversized frames and closes the
 * socket when the owning scope exits.
 */
/**
 * Pull mode: attaches to a listening `romacode-worker serve` (or a relay-bridged worker) over any binary
 * `Link.Carrier`, authenticates via Noise XX against `peerKey`, and returns a scoped `Environment.Driver`.
 */
 readonly fixed?: Link.Fixed; readonly machine?: Machine.Interface },
) {
  const environmentID = Environment.ID.make(id)
  const served = yield* Link.serveDirect(carrier, { machine: environmentID, peerKey: options.peerKey }, options.fixed)
  return yield* fromConnection(environmentID, served.connection, options.machine)
})



/**
 * Pipe mode: speaks 4-byte big-endian length-prefixed `wire.ts` JSON frames over an already-authenticated
 * duplex byte stream (such as `ssh host romacode-worker stdio` or container `exec`) and returns a scoped `Environment.Driver`.
 */"#;
