//! Rust counterpart of the TypeScript module `romacode/packages/simulation/src/control-server.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Fiber, FiberSet, Queue, Stream } from "effect"
//   import { SimulationProtocol } from "./protocol"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Server {
    pub url: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SocketData {
    pub drive: Option<String /* true */>,
    pub attachment: Option<String /* Fiber.Fiber<void> */>,
    pub closed: Option<String /* true */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Socket {
    pub data: SocketData,
    pub send: String /* (message: string) => Effect.Effect<void> */,
}
pub fn start(_options______readonly_endpoint__string___readonly_label__string___readonly_data________SocketData___readonly_decode___input__string_____Effect_Effect_RequestType__Error____readonly_handle___socket__Socket__request__RequestType_____Effect_Effect_unknown__unknown__Services____readonly_close____socket__Socket_____Effect_Effect_void__never__Services___: String) {
    // return Effect.gen(function* () {
    //     const messages = yield* Queue.bounded<{ readonly socket: Socket
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"interface Request {
  readonly id?: string | number | null
}





const maxOutboundBytes = 64 * 1024 * 1024

 readonly input: string }>(256)
    yield* Stream.fromQueue(messages).pipe(
      Stream.runForEach((message) =>
        options.decode(message.input).pipe(
          Effect.flatMap((request) =>
            options.handle(message.socket, request).pipe(
              Effect.matchEffect({
                onFailure: (error) => send(message.socket, SimulationProtocol.JsonRpc.failure(request.id, error)),
                onSuccess: (result) => send(message.socket, SimulationProtocol.JsonRpc.success(request.id, result)),
              }),
            ),
          ),
          Effect.catch((error) => send(message.socket, SimulationProtocol.JsonRpc.failure(undefined, error))),
          Effect.catchCause((cause) => Effect.logWarning(`${options.label}: request failed`, cause)),
        ),
      ),
      Effect.forkScoped,
    )
    const url = yield* Effect.try({ try: () => new URL(options.endpoint), catch: (cause) => cause })
    const websocket = yield* Effect.promise(() => import("ws"))
    const runPromise = yield* FiberSet.makeRuntimePromise<Services, void, never>()
    const endpoint = yield* Effect.acquireRelease(
      Effect.tryPromise(
        () =>
          new Promise<{
            readonly close: () => Promise<void>
            readonly url: string
          }>((resolve, reject) => {
            const server = new websocket.WebSocketServer({ host: url.hostname, port: Number(url.port) })
            const sockets = new Map<
              InstanceType<typeof websocket.WebSocket>,
              { socket: Socket; cleanup: () => Promise<void> }
            >()
            const report = (scope: string, cause: unknown) =>
              void runPromise(Effect.logWarning(`${options.label}: ${scope} error`, cause))
            const onServerError = (cause: Error) => report("server", cause)
            const onStartupError = (cause: Error) => {
              server.off("listening", onListening)
              server.on("error", onServerError)
              reject(cause)
            }
            const onListening = () => {
              server.off("error", onStartupError)
              server.on("error", onServerError)
              // Port 0 asks the kernel for one; report the address it gave, as the Rust endpoint does.
              const address = server.address()
              const port = typeof address === "object" && address !== null ? address.port : Number(url.port)
              resolve({
                url: `ws://${url.hostname}:${port}`,
                close: async () => {
                  const accepted = Array.from(sockets.entries())
                  accepted.forEach(([connection, record]) => {
                    record.socket.data.closed = true
                    connection.terminate()
                  })
                  await Promise.all([
                    new Promise<void>((resolveClose, rejectClose) => {
                      server.close((cause) => (cause ? rejectClose(cause) : resolveClose()))
                      // Bun releases the listener but does not invoke ws' close callback after an upgraded socket.
                      queueMicrotask(() => {
                        if (server.address() === null) resolveClose()
                      })
                    }),
                    Promise.all(accepted.map(([, record]) => record.cleanup())),
                  ])
                  server.off("error", onServerError)
                },
              })
            }
            server.once("listening", onListening)
            server.once("error", onStartupError)
            server.on("connection", (connection) => {
              let pendingBytes = 0
              let outbound = Promise.resolve()
              let cleanup: Promise<void> | undefined
              const socket: Socket = {
                data: options.data(),
                send: (message) =>
                  Effect.tryPromise({
                    try: () => {
                      const bytes = Buffer.byteLength(message)
                      if (bytes > maxOutboundBytes || pendingBytes + bytes > maxOutboundBytes)
                        return Promise.reject(new Error(`Simulation outbound queue exceeds ${maxOutboundBytes} bytes`))
                      pendingBytes += bytes
                      const current = outbound.then(
                        () =>
                          new Promise<void>((resolveSend, rejectSend) => {
                            if (connection.readyState !== websocket.WebSocket.OPEN) {
                              rejectSend(new Error("Simulation control socket is not open"))
                              return
                            }
                            connection.send(message, (cause) => (cause ? rejectSend(cause) : resolveSend()))
                          }),
                      )
                      outbound = current.catch(() => undefined)
                      return current.finally(() => {
                        pendingBytes -= bytes
                      })
                    },
                    catch: (cause) => (cause instanceof Error ? cause : new Error(String(cause))),
                  }).pipe(
                    Effect.tapError(() =>
                      Effect.sync(() => {
                        connection.terminate()
                      }),
                    ),
                    Effect.orDie,
                  ),
              }
              const close = () => {
                socket.data.closed = true
                cleanup ??= runPromise(options.close?.(socket) ?? Effect.void).finally(() => sockets.delete(connection))
                return cleanup
              }
              sockets.set(connection, { socket, cleanup: close })
              connection.on("close", () => void close())
              connection.on("error", (cause) => {
                report("socket", cause)
                connection.t"#;
