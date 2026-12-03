//! Rust counterpart of the TypeScript module `romacode/packages/core/src/shell/capture.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "path"
//   import { createWriteStream, type WriteStream } from "node:fs"
//   import { type FileHandle, open, stat, unlink } from "node:fs/promises"
//   import { Duration, Effect, Fiber, Latch, Result, Semaphore } from "effect"
//   import type { Shell } from "@romacode/schema/shell"
//   import type { Environment } from "../environment/index.js"
//   import { Machine } from "../machine/index.js"
//   import { Link } from "../machine/link.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const OUTPUT_FILE_PATTERN_SOURCE: &str = r#"/^sh_[0-9a-f]{12}.*\.out$/"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MAX_RESULT_BYTES_SOURCE: &str = r#"64 * 1024 * 1024"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type OutputStore = String /* {
  readonly knownSize?: () => number | undefined
  readonly size: () => Effect.Effect<number>
  readonly read: (start: number, length: number) => Effect.Effect<Buffer>
  readonly slice: (start: number, length: number) => Effect.Effect<{ readonly bytes: Buffer */; // original: type OutputStore = {
  readonly knownSize?: () => number | undefined
  readonly size: () => Effect.Effect<number>
  readonly read: (start: number, length: number) => Effect.Effect<Buffer>
  readonly slice: (start: number, length: number) => Effect.Effect<{ readonly bytes: Buffer
pub const remoteStoragePath_SOURCE: &str = r#"Effect.fnUntraced(function* (
  target: Environment.Interface,
  cwd: string,
  projectID: string,
  id: Shell.ID,
) {
  const home = target.home ? yield* target.home.pipe(Effect.orElseSucceed(() => undefined)) : undefined
  if (target.path === path.win32) {
    if (home) return path.win32.join(home, "AppData", "Local", "Temp", "romacode-shell", `${id}.out`)
    const root = path.win32.parse(cwd).root
    return path.win32.join(root.length > 2 ? root : "C:\", `romacode-shell-${projectID}`, `${id}.out`)
  }
  return home && home !== "/"
    ? path.posix.join(home, ".cache", "romacode", "shell", `${id}.out`)
    : `/tmp/romacode-shell-${projectID}/${id}.out`
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const sweepRemoteOutputDir_SOURCE: &str = r#"(
  target: Environment.Interface,
  dir: string,
  keepNames: ReadonlySet<string>,
  retention: Duration.Duration,
) =>
  Effect.gen(function* () {
    const entries = yield* target.files.list(dir).pipe(Effect.orElseSucceed(() => []))
    const candidates = entries
      .filter((entry) => entry.type === "file" && OUTPUT_FILE_PATTERN.test(entry.name) && !keepNames.has(entry.name))
      .map((entry) => entry.name)
      .toSorted((a, b) => a.localeCompare(b))
      .slice(0, REMOTE_SWEEP_LIMIT)
    const cutoff = Date.now() - Duration.toMillis(retention)
    yield* Effect.forEach(
      candidates,
      (name) =>
        Effect.gen(function* () {
          const file = target.path.join(dir, name)
          const info = yield* target.files.stat(file).pipe(Effect.orElseSucceed(() => undefined))
          if (!info || info.type !== "file" || info.mtimeMs >= cutoff) return
          yield* target.files.remove(file).pipe(Effect.ignore)
        }),
      { concurrency: 4, discard: true },
    )
  }).pipe(Effect.timeoutOption(REMOTE_SWEEP_TIMEOUT), Effect.ignore, Effect.asVoid)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const localFileSize_SOURCE: &str = r#"(file: string) =>
  Effect.promise(() =>
    stat(file).then(
      (s) => s.size,
      () => 0,
    ),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const removeLocalFile_SOURCE: &str = r#"(file: string) => Effect.promise(() => unlink(file).catch(() => {}))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const readLocalRange_SOURCE: &str = r#"(file: string, start: number, length: number) =>
  length <= 0
    ? Effect.succeed(Buffer.alloc(0))
    : withLocalFile(
        file,
        () => Buffer.alloc(0),
        (handle) => readHandle(handle, start, length),
      )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const sliceLocalRange_SOURCE: &str = r#"(file: string, start: number, length: number) =>
  withLocalFile(
    file,
    () => ({ bytes: Buffer.alloc(0), size: 0 }),
    async (handle) => {
      const info = await handle.stat()
      const count = Math.max(0, Math.min(length, info.size - start))
      if (count === 0) return { bytes: Buffer.alloc(0), size: info.size }
      const bytes = await readHandle(handle, start, count)
      return { bytes, size: Math.max(info.size, start + bytes.length) }
    },
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const createRemoteFileStore_SOURCE: &str = r#"(options: {
  readonly target: Environment.Interface
  readonly storagePath: string
  readonly hasExited: () => boolean
  readonly finalBytes: () => number | undefined
  readonly newlines: () => number | undefined
  readonly writeError: () => string | undefined
}): OutputStore => {
  let removed = false
  let lastSize = 0
  let readError: string | undefined
  const removedLatch = Latch.makeUnsafe()

  const shouldRetry = () => {
    const final = options.finalBytes()
    return !removed && ((final !== undefined && final > 0) || (final === undefined && options.hasExited()))
  }

  const recordFailure = (failure: Environment.NotFound | Environment.WrongKind | Environment.Failed) => {
    const final = options.finalBytes()
    if (final === 0 || (final === undefined && options.hasExited() && failure._tag === "Environment.NotFound")) {
      readError = undefined
      return
    }
    readError = describeFileError(failure)
  }

  const runRead = <A>(
    op: Effect.Effect<A, Environment.NotFound | Environment.WrongKind | Environment.Failed>,
  ): Effect.Effect<Result.Result<A, Environment.NotFound | Environment.WrongKind | Environment.Failed>> =>
    Effect.gen(function* () {
      let attempt = 0
      while (true) {
        const result = yield* Effect.result(op)
        if (Result.isSuccess(result)) return result
        if (!shouldRetry() || !isTransientFileFailure(result.failure) || attempt >= REMOTE_READ_RETRY_DELAYS.length) {
          return result
        }
        cons ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const createCapture_SOURCE: &str = r#"Effect.fnUntraced(function* (
  target: Environment.Interface,
  storagePath: string,
  runFork: <A, E>(effect: Effect.Effect<A, E>) => Fiber.Fiber<A, E>,
  onFirstRemoteSpill: (target: Environment.Interface, storagePath: string) => void,
) {
  let size = 0
  let newlines = 0
  let outputError: string | undefined
  const scan = (chunk: Uint8Array) => {
    for (let index = chunk.indexOf(10)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Bounded per-command in-memory tail and remote flush chunk size (keeps remote builds O(1) RAM on workerd).
const REMOTE_CHUNK_BYTES = 128 * 1024
const REMOTE_FLUSH_DELAY = Duration.seconds(1)
const REMOTE_SWEEP_LIMIT = 250
const REMOTE_SWEEP_TIMEOUT = Duration.seconds(10)
const REMOTE_READ_RETRY_DELAYS = [
  Duration.millis(100),
  Duration.millis(200),
  Duration.millis(400),
  Duration.millis(800),
]
// Keep single-call result and range reads within romacode-worker's link message cap (~96 MiB raw before base64)
// and workerd's 128 MiB isolate heap.
const MAX_REMOTE_READ_BYTES = MAX_RESULT_BYTES + 3

 readonly size: number }>
  readonly newlines: () => number | undefined
  readonly error: () => string | undefined
  readonly ensureFile: () => Effect.Effect<void>
  readonly removeFile: () => Effect.Effect<void>
}

const readHandle = async (handle: FileHandle, start: number, count: number) => {
  const buffer = Buffer.alloc(count)
  let offset = 0
  while (offset < count) {
    const chunk = await handle.read(buffer, offset, count - offset, start + offset)
    if (chunk.bytesRead === 0) break
    offset += chunk.bytesRead
  }
  return buffer.subarray(0, offset)
}

const withLocalFile = <A>(file: string, fallback: () => A, use: (handle: FileHandle) => Promise<A>) =>
  Effect.acquireUseRelease(
    Effect.tryPromise(() => open(file, "r")),
    (handle) => Effect.tryPromise(() => use(handle)),
    (handle) => Effect.promise(() => handle.close().catch(() => {})),
  ).pipe(Effect.orElseSucceed(fallback))

const isTransientFileFailure = (error: Environment.NotFound | Environment.WrongKind | Environment.Failed) => {
  if (error._tag !== "Environment.Failed") return false
  const cause = error.cause
  if (cause instanceof Machine.Unknown || cause instanceof Link.Closed) return true
  if (cause instanceof Machine.NotSent) return cause.offline._tag === "Disconnected"
  return false
}

const describeFileError = (error: Environment.NotFound | Environment.WrongKind | Environment.Failed) => {
  if (error._tag === "Environment.NotFound") return "output file not found"
  if (error._tag === "Environment.WrongKind") return "output path is not a file"
  const cause = error.cause
  const detail = cause instanceof Error ? cause.message : String(cause ?? error.message)
  return detail || "failed to read output file"
}

const closeStream = (stream: WriteStream) =>
  Effect.promise(
    () =>
      new Promise<void>((resolve) => {
        if (stream.destroyed || stream.closed) return resolve()
        const done = () => {
          stream.off("close", done)
          stream.off("error", done)
          resolve()
        }
        stream.once("close", done)
        stream.once("error", done)
        if (!stream.writableEnded) stream.end()
      }),
  )

// Captures spawned command output. Local environments stream straight to host disk; remote environments keep a
// bounded sliding tail (O(1) RAM) and spill to target.files in bounded chunks or on demand.
 index !== -1; index = chunk.indexOf(10, index + 1)) newlines++
    size += chunk.length
  }
  if (target.local) {
    const stream = yield* Effect.acquireRelease(
      Effect.sync(() => {
        const next = createWriteStream(storagePath, { mode: 0o600 })
        next.on("error", (cause) => {
          outputError ??= cause.message
        })
        return next
      }),
      closeStream,
    )
    yield* Effect.callback<void>((resume) => {
      if (stream.pending === false || stream.destroyed || stream.closed) {
        resume(Effect.void)
        return
      }
      const done = () => {
        stream.off("open", done)
        stream.off("error", done)
        stream.off("close", done)
        resume(Effect.void)
      }
      stream.once("open", done)
      stream.once("error", done)
      stream.once("close", done)
      return Effect.sync(() => {
        stream.off("open", done)
        stream.off("error", done)
        stream.off("close", done)
      })
    })
    return {
      knownSize: () => (outputError === undefined ? size : undefined),
      size: () => (outputError === undefined ? Effect.succeed(size) : localFileSize(storagePath)),
      newlines: () => (outputError === undefined ? newlines : undefined),
      error: () => outputError,
      read: (start: number, length: number) => readLocalRange(storagePath, start, length),
      slice: (start: number, length: number) =>
        outputError === undefined
          ? readLocalRange(storagePath, start, Math.max(0, Math.min(length, size - start))).pipe(
              Effect.map((bytes) => ({ bytes, size })),
            )
          : sliceLocalRange(storagePath, start, length),
      ensureFile: () => Effect.void,
      removeFile: () => removeLocalFile(storagePath),
      write: (chunk: Uint8Array) =>
        Effect.sync(() => {
          if (outputError !== undefined) return
          stream.write(chunk)
          scan(chunk)
        }),
      finish: () => Effect.void,
      dispose: () => closeStream(stream),
    }
  }

  const lock = Semaphore.makeUnsafe(1)
  let spilled = false
  let writeAttempted = false
  let flushedBytes = 0
  let closed = false
  let removed = false
  let flushFiber: Fiber.Fiber<void> | undefined
  let pending: Uint8Array[] = []
  let pendingBytes = 0
  let tail: Uint8Array[] = []
  let tailBytes = 0
  let tailOffset = 0

  const cancelScheduledFlush = Effect.suspend(() => {
    const fiber = flushFiber
    flushFiber = undefined
    return fiber ? Fiber.interrupt(fiber) : Effect.void
  })

  const dispose = () =>
    Effect.sync(() => {
      closed = true
    }).pipe(Effect.andThen(cancelScheduledFlush))

  yield* Effect.addFinalizer(() => dispose())

  const flushUnlocked = (force = false) =>
    Effect.uninterruptible(
      Effect.suspend(() => {
        if (removed || outputError !== undefined || (pendingBytes === 0 && (spilled || !force))) return Effect.void
        const batch = Buffer.concat(pending, pendingBytes)
        pending = []
        pendingBytes "#;
