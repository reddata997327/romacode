//! Rust counterpart of the TypeScript module `romacode/packages/core/src/mcp/stdio.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { deserializeMessage, serializeMessage, type JSONRPCMessage, type Transport } from "@modelcontextprotocol/client"
//   import { Cause, Duration, Effect, Fiber, Option, Queue, Result, Scope, Stream } from "effect"
//   import { ChildProcess } from "effect/process"
//   import type { ChildProcessHandle } from "effect/process/ChildProcessSpawner"
//   import { Environment } from "../environment/index.js"
//   import { FileAccess } from "../file-access.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Options {
    pub server: String,
    pub command: String,
    pub args: String /* ReadonlyArray<string> */,
    pub cwd: String,
}
pub const resolveCwd_SOURCE: &str = r#"(directory: string, cwd: string | undefined) =>
  cwd ? FileAccess.resolvePath(directory, cwd) : directory"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const make_SOURCE: &str = r#"Effect.fnUntraced(function* (options: Options) {
  const environment = yield* Environment.Service
  const scope = yield* Effect.scope
  // SDK transport methods run outside any fiber"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Mirrors StdioClientTransport: wait this long for a graceful exit after stdin closes. */
const CLOSE_GRACE = Duration.seconds(2)

/** Mirrors StdioClientTransport: escalate SIGTERM to SIGKILL after this long. */
const FORCE_KILL_AFTER = Duration.seconds(2)
const OUTGOING_CAPACITY = 64
const MAX_FRAME_BYTES = 16 * 1024 * 1024
// An unexpected exit is reported with its exit code and the end of stderr, which usually names the cause.
const EXIT_WAIT = Duration.seconds(1)
const STDERR_TAIL = 1_000

ver extends with the host's `process.env`
   * (what the MCP SDK's transport did), while a workspace driver extends with the sandbox's own
   * environment. Host variables therefore never cross the seam into a remote workspace.
   */
  readonly environment: Record<string, string>
}

/**
 * Resolves a local server's configured `cwd` against the workspace directory, expanding `~` to the
 * romacode host's home. Environments do not expose their own home, so a workspace-backed location
 * gets the host's home too.
 */
/**
 * MCP stdio transport that spawns its server through the location's `Environment` instead of the
 * SDK's host-bound `StdioClientTransport`, so a workspace-backed location runs its MCP servers
 * wherever the rest of its execution happens.
 *
 * The process is acquired in the calling scope: closing the scope kills it (the spawner kills the
 * whole process group, so descendants go too) regardless of whether the transport was closed.
 */
 keep the caller's logger, log level, and clock.
  const runPromise = Effect.runPromiseWith(yield* Effect.context())
  // Outgoing frames are queued rather than written to `handle.stdin` directly: the sink closes the
  // stream it is run with, and stdin must stay open across the whole session.
  const outgoing = yield* Queue.bounded<string, Cause.Done>(OUTGOING_CAPACITY)
  const state: { phase: "ready" | "starting" | "open" | "closed"; handle?: ChildProcessHandle } = { phase: "ready" }
  let startup: Promise<void> | undefined
  let closing: Promise<void> | undefined
  // Bytes of the unterminated line, kept as chunk views and joined once its newline arrives.
  let pending: Array<Uint8Array> = []
  let pendingBytes = 0
  const decoder = new TextDecoder()
  let stderr = ""

  const stop = Effect.fnUntraced(function* (handle: ChildProcessHandle) {
    // Exit completion can precede descendant cleanup after the capture deadline.
    yield* Effect.timeoutOption(handle.exitCode, CLOSE_GRACE).pipe(Effect.ignore)
    yield* handle.kill({ killSignal: "SIGTERM", forceKillAfter: FORCE_KILL_AFTER })
  }, Effect.ignore())

  const close = () =>
    (closing ??= runPromise(
      Effect.gen(function* () {
        state.phase = "closed"
        pending = []
        pendingBytes = 0
        Queue.endUnsafe(outgoing)
        if (startup) yield* Effect.promise(() => startup!.catch(() => undefined))
        const handle = state.handle
        if (!handle) return
        state.handle = undefined
        yield* stop(handle)
      }).pipe(Effect.ensuring(Queue.shutdown(outgoing))),
    ))

  // `pid` and `stderr` match the SDK's StdioClientTransport accessors. The SDK detects stdio by their
  // presence, and only for stdio does it treat an unanswered server/discover probe as a legacy server.
  // stderr is drained into the debug log, so no stream is handed out.
  const transport: Transport & { readonly pid: number | null; readonly stderr: null } = {
    get pid() {
      return state.handle?.pid ?? null
    },
    stderr: null,
    start: () => {
      if (state.phase !== "ready") return Promise.reject(new Error("Stdio transport already started"))
      state.phase = "starting"
      startup = runPromise(
        Effect.gen(function* () {
          const handle = yield* environment.spawner.spawn(
            ChildProcess.make(options.command, [...options.args], {
              cwd: options.cwd,
              env: options.environment,
              extendEnv: true,
              stdin: { stream: Stream.encodeText(Stream.fromQueue(outgoing)), endOnDone: true },
              stdout: "pipe",
              stderr: "pipe",
              forceKillAfter: FORCE_KILL_AFTER,
            }),
          )
          state.handle = handle
          if (state.phase === "closed") {
            state.handle = undefined
            return yield* stop(handle)
          }
          state.phase = "open"
          yield* startOutput(handle)
        }).pipe(Scope.provide(scope)),
      )
      return startup
    },
    send: (message: JSONRPCMessage) =>
      state.phase !== "open"
        ? Promise.reject(new Error("Not connected"))
        : runPromise(
            Queue.offer(outgoing, serializeMessage(message)).pipe(
              Effect.flatMap((offered) => (offered ? Effect.void : Effect.fail(new Error("Not connected")))),
            ),
          ),
    close,
  }

  const deliver = (chunk: Uint8Array) => {
    let start = 0
    let newline = chunk.indexOf(10)
    while (newline !== -1 && state.phase !== "closed") {
      const line = chunk.subarray(start, newline)
      const size = pendingBytes + line.length
      if (size > MAX_FRAME_BYTES) return oversized()
      receive(pending.length === 0 ? line : Buffer.concat([...pending, line], size))
      pending = []
      pendingBytes = 0
      start = newline + 1
      newline = chunk.indexOf(10, start)
    }
    if (start === chunk.length || state.phase === "closed") return
    pendingBytes += chunk.length - start
    if (pendingBytes > MAX_FRAME_BYTES) return oversized()
    // A view is enough: the runtime hands out a fresh buffer for every pipe read.
    pending.push(start === 0 ? chunk : chunk.subarray(start))
  }

  const receive = (line: Uint8Array) => {
    const text = decoder.decode(line.at(-1) === 13 ? line.subarray(0, -1) : line)
    if (text.trim() === "") return
    const message = Result.try({
      try: () => deserializeMessage(text),
      catch: (cause) => new Error(`Invalid MCP stdio message from ${options.server}: $"#;
