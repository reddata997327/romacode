//! Rust counterpart of the TypeScript module `romacode/packages/core/test/fixture/machine-worker.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { posix, win32 } from "node:path"
//   import { Environment } from "@romacode/core/environment/index"
//   import { Machine } from "@romacode/core/machine/index"
//   import { Cause, Deferred, Effect, Fiber, Queue, Result, Schema, Stream } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Run {
    pub id: String /* Machine.ProcessID */,
    pub pid: f64,
    pub argv: String /* ReadonlyArray<string> */,
    pub cwd: String,
    pub env: String /* Readonly<Record<string, string>> */,
    pub outputFile: Option<String>,
    pub traps: String /* Set<string> */,
    pub input: Vec<Vec<u8>>,
    pub inputReceived: String /* Deferred.Deferred<void> */,
    pub inputClosed: bool,
    pub print: String /* (output: string | Uint8Array, stream?: "stderr") => Effect.Effect<void> */,
    pub failOutput: String /* (message: string) => Effect.Effect<void> */,
    pub exit: String /* (code: number) => Effect.Effect<void> */,
}
pub const makePeers_SOURCE: &str = r#"() => ({
  waiting: new Map<Machine.PeerLink, Answer>(),
  receives: new Map<
    string,
    {
      readonly link: Machine.PeerLink
      readonly path: string
      readonly files: Environment.Files
      readonly answer: Answer
    }
  >(),
  allows: new Map<string, { readonly link: Machine.PeerLink"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Peers = String /* ReturnType<typeof makePeers> */; // original: type Peers = ReturnType<typeof makePeers>
pub const makeWorker_SOURCE: &str = r#"(
  host: {
    readonly connect: (connection: Machine.Connection) => Effect.Effect<void, unknown>
  },
  peers = makePeers(),
  system: Pick<Machine.Hello, "os" | "home" | "shell" | "version" | "capabilities"> = {
    os: "linux",
    home: "/home/worker",
  },
) =>
  Effect.gen(function* () {
    const scope = yield* Effect.scope
    const files = Environment.makeMemoryDriver()
    const fs = Environment.makeFiles(files)
    const runs: Run[] = []
    /** Every message that reached the worker. */
    const received: Machine.ToWorker[] = []
    /** Every message the worker emitted while open or disconnected. */
    const emitted: Message[] = []
    const drops: Array<{ readonly direction: Direction"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** A process the fake worker ran. The test decides what it prints and when it exits. */


interface Process {
  readonly run: Run
  readonly outputFile?: string
  output: Uint8Array
  bytes: number
  lines: number
  outputError?: string
  chunks: Array<{ offset: number; data: Uint8Array; stream: "stdout" | "stderr" }>
  ended?: { readonly code: number } | { readonly code: null; readonly signal: string }
  /** Bytes sent on the current connection; absent when not attached. */
  sent?: number
}

type Message = Exclude<Machine.FromWorker, Machine.Hello>

interface Link {
  open: boolean
  readonly queue: Queue.Queue<Message, Cause.Done>
  fiber?: Fiber.Fiber<void, unknown>
}

type Direction = "home" | "worker"

type Answer = (failure?: string) => void

/**
 * The network between fake workers: a link is up once one worker accepted it and the other dialled it, and a file a
 * worker sends lands in the files of the worker that holds the token's receive.
 */
 readonly port: number }>(),
  forwards: new Map<string, { readonly link: Machine.PeerLink; readonly port: number }>(),
})
/**
 * A worker in memory that keeps the worker's rules: files on a memory driver, scripted processes, and controls to
 * cut, restore and redial the connection, drop the next message of a type heading either way, and restart. Its
 * connections are served in the caller's scope. `system` is what its hello says it runs on, and `version` the
 * version it says it is; it answers an update to that version `up-to-date` and any other `downloading`.
 */
 readonly type: string }> = []
    let instance = Machine.Instance.make(crypto.randomUUID())
    let table = new Map<Machine.ProcessID, Process>()
    /** Processes the next hello still lists, then forgets before the home can attach. */
    const forgetting = new Set<Machine.ProcessID>()
    let link: Link | undefined
    /** Peer links that are up. Like the worker's, they outlive its connection to the home. */
    let up = new Set<Machine.PeerLink>()

    const dropped = (direction: Direction, type: string) => {
      const index = drops.findIndex((drop) => drop.direction === direction && drop.type === type)
      if (index !== -1) drops.splice(index, 1)
      return index !== -1
    }

    const emit = (message: Message) => {
      emitted.push(message)
      if (link?.open && !dropped("home", message.type)) Queue.offerUnsafe(link.queue, message)
    }

    // Sends what an attachment has not seen, then the exit once everything is sent.
    const flush = (process: Process) => {
      if (process.sent === undefined) return
      if (process.outputFile !== undefined) {
        process.sent = process.bytes
        if (!process.ended) return
        process.sent = undefined
        emit({
          type: "exit",
          id: process.run.id,
          bytes: process.bytes,
          ...process.ended,
          lines: process.lines,
          ...(process.outputError === undefined ? {} : { outputError: process.outputError }),
        })
        return
      }
      const from = process.sent
      process.sent = process.output.length
      for (const chunk of process.chunks) {
        if (chunk.offset + chunk.data.length <= from) continue
        const skip = Math.max(0, from - chunk.offset)
        emit({
          type: "output",
          id: process.run.id,
          ...chunk,
          offset: chunk.offset + skip,
          data: chunk.data.subarray(skip),
        })
      }
      if (!process.ended) return
      process.sent = undefined
      emit({ type: "exit", id: process.run.id, bytes: process.output.length, ...process.ended })
    }

    const start = (message: Extract<Machine.ToWorker, { type: "start" }>) => {
      if (table.has(message.id)) return emit({ type: "failed", id: message.id, request: "start", message: "exists" })
      if (message.outputFile !== undefined) {
        const pathRules = system.os === "win32" ? win32 : posix
        if (!message.outputFile || !pathRules.isAbsolute(message.outputFile)) {
          return emit({ type: "failed", id: message.id, request: "start", message: "outputFile must be absolute" })
        }
        const existing = Effect.runSync(Effect.result(fs.stat(message.outputFile)))
        if (Result.isSuccess(existing)) {
          return emit({ type: "failed", id: message.id, request: "start", message: "File exists" })
        }
        const created = Effect.runSync(Effect.result(fs.write(message.outputFile, new Uint8Array())))
        if (Result.isFailure(created)) {
          return emit({ type: "failed", id: message.id, request: "start", message: String(created.failure.cause) })
        }
      }
      const process: Process = {
        ...(message.outputFile === undefined ? {} : { outputFile: message.outputFile }),
        output: new Uint8Array(),
        bytes: 0,
        lines: 0,
        chunks: [],
        sent: 0,
        run: {
          id: message.id,
          pid: 1000 + runs.length,
          argv: message.argv,
          cwd: message.cwd,
          env: message.env,
          ...(message.outputFile === undefined ? {} : { outputFile: message.outputFile }),
          traps: new Set(),
          input: [],
          inputReceived: Deferred.makeUnsafe(),
          inputClosed: !message.stdin,
          print: (output, stream) =>
            Effect.sync(() => {
              const bytes = typeof output === "string" ? new TextEncoder().encode(output) : output
              if (process.outputFile !== undefined) {
                if (process.outputError !== undefined) return
                const written = Effect.runSync(Effect.result(fs.append(process.outputFile, bytes)))
                if (Result.isFailure(written)) {
                  process.outputError ??= String(written.failure.cause)
                  return
                }
                for (let index = bytes.indexOf(10); index !== -1; index = bytes.indexOf(10, index + 1)) {
                  process.lines++
                }
                process.bytes += "#;
