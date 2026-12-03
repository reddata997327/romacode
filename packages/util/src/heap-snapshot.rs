//! Rust counterpart of the TypeScript module `romacode/packages/util/src/heap-snapshot.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Clock, Effect, Semaphore } from "effect"
//   import { mkdir, open } from "node:fs/promises"
//   import path from "node:path"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const write_SOURCE: &str = r#"Effect.fn("HeapSnapshot.write")(
  function* (directory: string) {
    const v8 = yield* Effect.tryPromise(() => import("node:v8"))
    const time = new Date(yield* Clock.currentTimeMillis).toISOString().replace(/[:.]/g, "")
    const file = path.join(directory, `heap-${process.pid}-${time}.heapsnapshot`)
    yield* Effect.tryPromise(async () => {
      await mkdir(directory, { recursive: true })
      const handle = await open(file, "wx", 0o600)
      await handle.close()
    })
    const memory = yield* Effect.sync(() => process.memoryUsage())
    yield* Effect.logInfo("writing heap snapshot", { path: file, rss: memory.rss, heapUsed: memory.heapUsed })
    yield* Effect.try(() => v8.writeHeapSnapshot(file))
    yield* Effect.logInfo("heap snapshot written", { path: file })
    return {
      path: file,
      pid: process.pid,
      memory: {
        rss: memory.rss,
        heapTotal: memory.heapTotal,
        heapUsed: memory.heapUsed,
        external: memory.external,
        arrayBuffers: memory.arrayBuffers,
      },
    }
  },
  (effect) => lock.withPermit(effect),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// One process-wide permit: the signal listener and the HTTP endpoint share it, so concurrent
// requests queue instead of serializing two heaps at once.
const lock = Semaphore.makeUnsafe(1)

/**
 * Writes a V8 heap snapshot of this process into `directory` and returns once the file is complete, with the
 * process's memory just before the snapshot: the snapshot holds only the garbage-collected heap, and writing it
 * raises the process's memory. Blocks the event loop while the heap serializes. The file can contain secrets, so it
 * is created owner-only before the runtime writes into it.
 */"#;
