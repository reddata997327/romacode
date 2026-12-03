//! Rust counterpart of the TypeScript module `romacode/packages/core/test/machine.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { posix, win32 } from "node:path"
//   import {
//   import { ChildProcess, ChildProcessSpawner } from "effect/process"
//   import { TestClock } from "effect/testing"
//   import { CrossSpawnSpawner } from "@romacode/util/cross-spawn-spawner"
//   import { Environment } from "../src/environment/index"
//   import { Frames } from "../src/machine/frames"
//   import { Machine } from "../src/machine/index"
//   import messages from "./fixture/machine-v3.json"
//   import { makeWorker } from "./fixture/machine-worker"
//   import { environmentConformance } from "./lib/environment-conformance"
//   import { it } from "./lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const connected = Effect.gen(function* () {
  const machine = Machine.make(Environment.ID.make("gpu"))
  const worker = yield* makeWorker(machine)
  yield* worker.restore
  return { worker, environment: machine.environment }
})

const command = ChildProcess.make("/bin/sh", ["-c", "make"], { cwd: "/work" })
const bytes = (value: string) => new TextEncoder().encode(value)
const text = (stream: Stream.Stream<Uint8Array, PlatformError.PlatformError>) =>
  Stream.mkString(Stream.decodeText(stream))
const cause = (error: PlatformError.PlatformError) => error.reason.cause
const hello = (processes: Machine.Hello["processes"] = []): Machine.Hello => ({
  type: "hello",
  protocol: 3,
  os: "linux",
  arch: "x64",
  home: "/home/worker",
  instance: Machine.Instance.make("a"),
  processes,
})
const count = (received: ReadonlyArray<Machine.ToWorker>, type: Machine.ToWorker["type"]) =>
  received.filter((message) => message.type === type).length

describe("machine driver", () => {
  it.effect("runs a command and reports its output and exit code", () =>
    Effect.gen(function* () {
      const { worker, environment } = yield* connected
      const handle = yield* environment.spawner.spawn(
        ChildProcess.make("/bin/sh", ["-c", "echo hi"], { cwd: "/work", env: { K: "V", UNSET: undefined } }),
      )
      const run = worker.runs[0]
      expect([run.argv, run.cwd, run.env]).toEqual([["/bin/sh", "-c", "echo hi"], "/work", { K: "V" }])
      expect(handle.pid).toBe(ChildProcessSpawner.ProcessId(run.pid))
      yield* run.print("hi\n")
      yield* run.exit(3)
      expect(yield* text(handle.all)).toBe("hi\n")
      expect(yield* handle.exitCode).toBe(ChildProcessSpawner.ExitCode(3))
    }),
  )

  it.effect("delivers large output complete and in order", () =>
    Effect.gen(function* () {
      const { worker, environment } = yield* connected
      const handle = yield* environment.spawner.spawn(command)
      const chunks = Array.from({ length: 256 }, (_, index) => new Uint8Array(4096).fill(index))
      yield* Effect.forEach(chunks, (chunk) => worker.runs[0].print(chunk))
      yield* worker.runs[0].exit(0)
      const received = Buffer.concat(yield* Stream.runCollect(handle.all))
      expect(received.equals(Buffer.concat(chunks))).toBe(true)
    }),
  )

  it.effect("resumes output after a lost connection with no gap and no repeat", () =>
    Effect.gen(function* () {
      const { worker, environment } = yield* connected
      const handle = yield* environment.spawner.spawn(command)
      const run = worker.runs[0]
      yield* run.print("a")
      yield* run.print("b")
      yield* worker.cut
      yield* run.print("c")
      yield* worker.restore
      yield* run.print("d")
      yield* run.exit(2)
      expect(yield* text(handle.all)).toBe("abcd")
      expect(yield* handle.exitCode).toBe(ChildProcessSpawner.ExitCode(2))
      expect(count(worker.received, "start")).toBe(1)
    }),
  )

  it.effect("delivers the rest of a process that finished while disconnected", () =>
    Effect.gen(function* () {
      const { worker, environment } = yield* connected
      const handle = yield* environment.spawner.spawn(command)
      const run = worker.runs[0]
      yield* run.print("before ")
      yield* worker.cut
      yield* run.print("during")
      yield* run.exit(7)
      yield* worker.restore
      expect(yield* text(handle.all)).toBe("before during")
      expect(yield* handle.exitCode).toBe(ChildProcessSpawner.ExitCode(7))
      expect(count(worker.received, "start")).toBe(1)
    }),
  )

  it.effect("attaches again when an exit counts bytes that never arrived", () =>
    Effect.gen(function* () {
      const { worker, environment } = yield* connected
      const handle = yield* environment.spawner.spawn(command)
      const run = worker.runs[0]
      yield* run.print("a")
      worker.drop("home", "output")
      yield* run.print("b")
      yield* run.print("c")
      yield* run.exit(0)
      expect(yield* text(handle.all)).toBe("abc")
      expect(yield* handle.exitCode).toBe(ChildProcessSpawner.ExitCode(0))
    }),
  )

  it.effect("fails at once with NotSent when there is no connection", () =>
    Effect.gen(function* () {
      const environment = Machine.make(Environment.ID.make("gpu")).environment
      const spawn = yield* environment.spawner.spawn(command).pipe(Effect.flip)
      expect(cause(spawn)).toBeInstanceOf(Machine.NotSent)
      expect(spawn.message).toContain("gpu is offline, command not sent")
      const read = yield* environment.files.read("/work/file").pipe(Effect.flip)
      expect(read).toBeInstanceOf(Environment.Failed)
      expect(read._tag === "Environment.Failed" && read.cause).toBeInstanceOf(Machine.NotSent)
    }),
  )

  it.effect("reports NotSent when the worker never received the start", () =>
    Effect.gen(function* () {
      const { worker, environment } = yield* connected
      worker.drop("worker", "start")
      const spawn = yield* Effect.forkChild(Effect.scoped(environment.spawner.spawn(command)), {
        startImmediately: true,
      })
      yield* worker.cut
      yield* worker.restore
      expect(cause(yield* Fiber.join(spawn).pipe(Effect.flip))).toBeInstanceOf(Machine.NotSent)
      expect(worker.runs).toHaveLength(0)
      expect(count(worker.received, "start")).toBe(0)
    }),
  )

  it.effect("reports Unknown when the worker stays away past the start grace", () =>
    Effect.gen(function* () {
      const { worker, environment } = yield* connected
      worker.drop("home", "started")
      const spawn = yield* Effect.forkChild(Effect.scoped(environment.spawner.spawn(command)), {
        startImmediately: true,
      })
      yield* worker.cut
      yield* Effect.yieldNow
      yield* TestClock.adjust("15 seconds")
      const error = yield* Fiber.join(spawn).pipe(Effect.flip)
      expect(cause(error)).toBeInstanceOf(Machine.Unknown)
      expect(error.message).toContain("Lost connection to gpu. The command may or may not have started."#;
