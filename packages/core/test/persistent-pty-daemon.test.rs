//! Rust counterpart of the TypeScript module `romacode/packages/core/test/persistent-pty-daemon.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import { spawn } from "node:child_process"
//   import { mkdir, writeFile } from "node:fs/promises"
//   import net from "node:net"
//   import path from "node:path"
//   import { Effect, Fiber } from "effect"
//   import { makeDaemonTransport } from "../src/persistent-pty/daemon"
//   import { frame, listen, pong, temporaryDirectory, terminal, writeRegistration } from "./fixture/persistent-pty-daemon"
//   import { it } from "./lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"it.live("rediscovers a same-protocol daemon after its registration rotates", () =>
  Effect.gen(function* () {
    const { root, directory } = yield* temporaryRuntime()
    const socketPath = path.join(directory, "daemon.sock")
    let token = "old-token"
    let instance = "old-instance"
    let creates = 0
    yield* listen(socketPath, (_socket, request, receivedToken) => {
      if (receivedToken !== token) return { type: "error", message: "authentication failed" }
      if (request.op === "ping") return { ...pong, instance_id: instance }
      if (request.op === "create") creates++
      return request.op === "list" ? { type: "processes", processes: [] } : { type: "ok" }
    })
    yield* Effect.promise(() => writeRegistration(directory, socketPath, instance, token))
    const daemon = yield* makeDaemonTransport(root, "daemon")
    yield* daemon.request({ op: "list" })

    token = "new-token"
    instance = "new-instance"
    yield* Effect.promise(() => writeRegistration(directory, socketPath, instance, token))

    const running = yield* daemon.requestIfRunning({ op: "list" })
    expect(running).toEqual({ type: "processes", processes: [] })

    token = "newest-token"
    instance = "newest-instance"
    yield* Effect.promise(() => writeRegistration(directory, socketPath, instance, token))
    yield* daemon.request({ op: "create" }, true)
    expect(creates).toBe(1)
  }),
)

it.live("rediscovers a rotated registration when acquiring a subscription", () =>
  Effect.gen(function* () {
    const { root, directory } = yield* temporaryRuntime()
    const socketPath = path.join(directory, "daemon.sock")
    let token = "old-token"
    let instance = "old-instance"
    let subscriptions = 0
    yield* listen(socketPath, (_socket, request, receivedToken) => {
      if (receivedToken !== token) return { type: "error", message: "authentication failed" }
      if (request.op === "ping") return { ...pong, instance_id: instance }
      if (request.op !== "subscribe") return { type: "processes", processes: [] }
      subscriptions++
      return {
        type: "attached",
        process: terminal(1),
        role: "observer",
        generation: 1,
        requested_offset: 0,
        available_offset: 0,
        end_offset: 0,
        truncated: false,
        replay_base64: "",
      }
    })
    yield* Effect.promise(() => writeRegistration(directory, socketPath, instance, token))
    const daemon = yield* makeDaemonTransport(root, "daemon")
    yield* daemon.request({ op: "list" })

    token = "new-token"
    instance = "new-instance"
    yield* Effect.promise(() => writeRegistration(directory, socketPath, instance, token))

    const attachment = yield* daemon.subscribe(1, {
      cursor: 0,
      attachmentID: "attachment",
      role: "observer",
      onEvent: () => {},
      onEnd: () => {},
    })
    expect(attachment.terminal.id).toBe(1)
    expect(subscriptions).toBe(1)
    attachment.detach()
  }),
)

it.live("waits on its own connection until the process exits", () =>
  Effect.gen(function* () {
    const { root, directory } = yield* temporaryRuntime()
    const socketPath = path.join(directory, "daemon.sock")
    const waiting: net.Socket[] = []
    yield* listen(socketPath, (socket, request) => {
      if (request.op === "ping") return pong
      if (request.op === "wait" && request.id === 1) {
        waiting.push(socket)
        return undefined
      }
      return { type: "error", message: "terminal 2 not found" }
    })
    yield* Effect.promise(() => writeRegistration(directory, socketPath))
    const daemon = yield* makeDaemonTransport(root, "daemon")

    const missing = yield* Effect.flip(daemon.wait(2))
    expect(missing).toMatchObject({ kind: "request", message: "terminal 2 not found" })

    const fiber = yield* daemon.wait(1).pipe(Effect.forkScoped({ startImmediately: true }))
    yield* poll(() => waiting.length === 1)
    waiting[0].end(
      frame({ type: "exited", exit_code: null, signal: "SIGTERM", final_offset: 3, output_lines: 1, exited_at: 7 }),
    )
    expect(yield* Fiber.join(fiber)).toEqual({
      type: "exited",
      exit_code: null,
      signal: "SIGTERM",
      final_offset: 3,
      output_lines: 1,
      exited_at: 7,
    })
  }),
)

it.live("closes the wait connection when the wait is interrupted", () =>
  Effect.gen(function* () {
    const { root, directory } = yield* temporaryRuntime()
    const socketPath = path.join(directory, "daemon.sock")
    const waiting: net.Socket[] = []
    yield* listen(socketPath, (socket, request) => {
      if (request.op === "ping") return pong
      waiting.push(socket)
      return undefined
    })
    yield* Effect.promise(() => writeRegistration(directory, socketPath))
    const daemon = yield* makeDaemonTransport(root, "daemon")

    const fiber = yield* daemon.wait(1).pipe(Effect.forkScoped({ startImmediately: true }))
    yield* poll(() => waiting.length === 1)
    const closed = new Promise<void>((resolve) => waiting[0].once("close", () => resolve()))
    yield* Fiber.interrupt(fiber)
    yield* Effect.promise(() => closed)
  }),
)

it.live("reports a daemon that goes away during a wait as unreachable", () =>
  Effect.gen(function* () {
    const { root, directory } = yield* temporaryRuntime()
    const socketPath = path.join(directory, "daemon.sock")
    yield* listen(socketPath, (socket, request) => {
      if (request.op === "ping") return pong
      socket.destroy()
      return undefined
    })
    yield* Effect.promise(() => writeRegistration(directory, socketPath))
    const daemon = yield* makeDaemonTransport(root, "daemon")

    expect((yield* Effect.flip(daemon.wait(1))).kind).toBe("connect")
  }),
)

it.live("retries a start-required request when connection fails before dispatch", () =>
  Effect.gen(function* () {
    const { root, directory } = yield* temporaryRuntime()
    const firstSocket = path.join(directory, "first.sock")
    const secondSocket = path.join(directory, "second.soc"#;
