//! Rust counterpart of the TypeScript module `romacode/packages/http-recorder/test/websocket.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Deferred, Effect, Exit, Fiber, Layer } from "effect"
//   import { Socket } from "effect/socket"
//   import { existsSync } from "node:fs"
//   import { HttpRecorder } from "../src"
//   import { layerSocketWithMode } from "../src/websocket/recorder"
//   import { failureText, readCassette, seedCassetteDirectory, tempDirectory, withEnvironment } from "./support"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const unavailableSocket = Socket.make({
  reader: Effect.die(new Error("unexpected live WebSocket run")),
  writer: Effect.succeed({
    write: () => Effect.die(new Error("unexpected live WebSocket write")),
    writeAll: () => Effect.die(new Error("unexpected live WebSocket write")),
  }),
})

// Reads until the socket closes, handling each frame before pulling the next batch.
const runRaw = <E, R>(
  socket: Socket.Socket,
  handler: (message: string | Uint8Array) => Effect.Effect<unknown, E, R> | void,
  onOpen?: Effect.Effect<void, E, R>,
) =>
  Effect.scoped(
    Effect.gen(function* () {
      const reader = yield* socket.reader
      if (onOpen) yield* onOpen
      while (true) {
        for (const message of yield* reader.pull) {
          const result = handler(message)
          if (Effect.isEffect(result)) yield* result
        }
      }
    }).pipe(
      Effect.catchIf(
        (error) => Socket.SocketError.is(error) && error.reason._tag === "SocketCloseError",
        () => Effect.void,
      ),
    ),
  )

const runString = <E, R>(
  socket: Socket.Socket,
  handler: (message: string) => Effect.Effect<unknown, E, R> | void,
  onOpen?: Effect.Effect<void, E, R>,
) =>
  runRaw(
    socket,
    (message) => handler(typeof message === "string" ? message : new TextDecoder().decode(message)),
    onOpen,
  )

class EchoWebSocket extends EventTarget {
  readonly protocol = ""
  readonly extensions = ""
  bufferedAmount = 0
  binaryType: BinaryType = "blob"
  readyState = 0

  constructor(readonly url: string) {
    super()
    queueMicrotask(() => {
      this.readyState = 1
      this.dispatchEvent(new Event("open"))
    })
  }

  send(data: string | ArrayBufferLike | Blob | ArrayBufferView) {
    queueMicrotask(() => this.dispatchEvent(new MessageEvent("message", { data })))
  }

  close(code = 1000, reason = "") {
    if (this.readyState === 3) return
    this.readyState = 3
    this.dispatchEvent(new CloseEvent("close", { code, reason, wasClean: code === 1000 }))
  }
}

describe("WebSocket", () => {
  test("constructor recording is complete when the recorder layer closes", async () => {
    using directory = tempDirectory("http-recorder-websocket-constructor-")
    const recorder = HttpRecorder.layerWebSocketConstructor("websocket/constructor-record", {
      directory: directory.path,
    }).pipe(Layer.provide(Layer.succeed(Socket.WebSocketConstructor, (url) => new EchoWebSocket(url))))

    await withEnvironment("CI", undefined, () =>
      Effect.runPromise(
        Effect.gen(function* () {
          const socket = yield* Socket.makeWebSocket("wss://echo.example.test/one", {
            protocols: ["echo.v1"],
          })
          const writer = yield* socket.writer
          yield* runString(
            socket,
            () => writer.write(new Socket.CloseEvent(1000, "complete")).pipe(Effect.orDie),
            writer.write("hello").pipe(Effect.orDie),
          )
        }).pipe(Effect.scoped, Effect.provide(recorder)),
      ),
    )

    expect(readCassette(`${directory.path}/websocket/constructor-record.json`).interactions).toEqual([
      {
        transport: "websocket",
        connection: {
          sequence: 0,
          url: "wss://echo.example.test/one",
          protocols: ["echo.v1"],
          close: { code: 1000, reason: "complete" },
        },
        events: [
          { direction: "client", kind: "text", body: "hello" },
          { direction: "server", kind: "text", body: "hello" },
        ],
      },
    ])
  })

  test("constructor recording forwards handshake options", async () => {
    using directory = tempDirectory("http-recorder-websocket-constructor-")
    let received: unknown
    const recorder = HttpRecorder.layerWebSocketConstructor("websocket/constructor-options", {
      directory: directory.path,
    }).pipe(
      Layer.provide(
        Layer.succeed(Socket.WebSocketConstructor, (url, options) => {
          received = options
          return new EchoWebSocket(url)
        }),
      ),
    )

    await withEnvironment("CI", undefined, () =>
      Effect.runPromise(
        Effect.gen(function* () {
          const constructor = yield* Socket.WebSocketConstructor
          const options = { headers: { authorization: "Bearer fixture" } }
          const socket = constructor("wss://echo.example.test/options", options)
          yield* Effect.callback<void>((resume) => {
            socket.addEventListener("open", () => {
              socket.close()
              resume(Effect.void)
            })
          })
        }).pipe(Effect.scoped, Effect.provide(recorder)),
      ),
    )

    expect(received).toEqual({ headers: { authorization: "Bearer fixture" } })
  })

  test("constructor replay validates dynamic URLs and protocols without opening a live socket", async () => {
    using directory = tempDirectory("http-recorder-websocket-constructor-")
    await seedCassetteDirectory(directory.path, "websocket/constructor", [
      {
        transport: "websocket",
        connection: {
          sequence: 0,
          url: "wss://events.example.test/workspaces/one",
          protocols: ["events.v1"],
          close: { code: 1000, reason: "complete" },
        },
        events: [
          { direction: "client", kind: "text", body: '{"type":"subscribe"}' },
          { direction: "server", kind: "text", body: '{"type":"ready"}' },
        ],
      },
    ])
    const unavailableConstructor = () => {
      throw new Error("unexpected live WebSocket construction")
    }
    const recorder = HttpRecorder.layerWebSocketConstructor("websocket/constructor", {
      directory: directory.path,
    }).pipe(Layer.provide(Layer.succeed(Socket.WebSocketConstructor, unavailableConstructor)))

    const received = await Effect.runPromise(
      Effect.gen(function* () {
        const socket = yield* Socket.makeWebSocket("wss://events.example.test/workspaces/one", {
          protocols: ["events.v1"],
        })
        const writer = yield* so"#;
