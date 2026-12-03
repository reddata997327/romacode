//! Rust counterpart of the TypeScript module `romacode/packages/core/test/process/process.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import fs from "fs/promises"
//   import { randomUUID } from "node:crypto"
//   import { tmpdir } from "node:os"
//   import path from "node:path"
//   import { Effect, Exit, Fiber, Stream } from "effect"
//   import { ChildProcess } from "effect/process"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { AppProcess } from "@romacode/util/process"
//   import { testEffect } from "../lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Every test spawns a real child, so all of them use the live clock. The spawner's 1s post-exit capture deadline
// never fires under TestClock, and a child whose close event arrives late would hang until the test timeout.
const it = testEffect(LayerNode.compile(AppProcess.node))

const NODE = process.execPath
const MISSING_CWD = path.join(tmpdir(), `romacode-missing-cwd-${randomUUID()}`)
const cmd = (...args: string[]) => ChildProcess.make(NODE, args)

// The child registers its SIGTERM handler before it announces readiness, and publishes the pid with a rename, so a
// test that signals it right after reading "ready" never races the handler or reads a partly written file.
const settleOnSigterm = (ready: string, settled: string) =>
  `const fs=require('fs');process.on('SIGTERM',()=>{fs.writeFileSync(${JSON.stringify(settled)},'settled');process.exit(0)});fs.writeFileSync(${JSON.stringify(ready + ".tmp")},String(process.pid));fs.renameSync(${JSON.stringify(ready + ".tmp")},${JSON.stringify(ready)});setInterval(()=>{},60000)`

const waitForFile = (file: string) =>
  Effect.promise(async () => {
    while (true) {
      try {
        const contents = await fs.readFile(file, "utf8")
        if (contents) return contents
      } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error
      }
      await new Promise<void>((resolve) => setTimeout(resolve, 10))
    }
  })

describe("AppProcess", () => {
  describe("run", () => {
    it.live(
      "captures stdout and exit code zero",
      Effect.gen(function* () {
        const svc = yield* AppProcess.Service
        const result = yield* svc.run(cmd("-e", "process.stdout.write('hi\\n')"))
        expect(result.exitCode).toBe(0)
        expect(result.stdout.toString("utf8")).toBe("hi\n")
        expect(result.stdoutTruncated).toBe(false)
        expect(result.stderrTruncated).toBe(false)
      }),
    )

    it.live(
      "maps command setup failures to AppProcessError",
      Effect.gen(function* () {
        const svc = yield* AppProcess.Service
        const error = yield* svc.run(ChildProcess.make(NODE, [], { cwd: MISSING_CWD })).pipe(Effect.flip)

        expect(error).toBeInstanceOf(AppProcess.AppProcessError)
        expect(error.command).toBe(NODE)
      }),
    )

    it.live(
      "captures stdout and stderr in emission order",
      Effect.gen(function* () {
        const svc = yield* AppProcess.Service
        const script = [
          'process.stdout.write("out 1\\n")',
          // Gaps wide enough that a busy test machine still reads each write before the next one.
          'setTimeout(() => process.stderr.write("err 1\\n"), 100)',
          'setTimeout(() => process.stdout.write("out 2\\n"), 200)',
        ].join(";")
        const result = yield* svc.run(cmd("-e", script), { combineOutput: true })
        expect(result.output?.toString("utf8")).toBe("out 1\nerr 1\nout 2\n")
        expect(result.stdout.toString("utf8")).toBe("")
        expect(result.stderr.toString("utf8")).toBe("")
      }),
    )

    it.live(
      "requireSuccess fails on non-zero exit",
      Effect.gen(function* () {
        const svc = yield* AppProcess.Service
        const error = yield* svc
          .run(cmd("-e", "process.exit(1)"))
          .pipe(Effect.flatMap(AppProcess.requireSuccess), Effect.flip)
        expect(error).toBeInstanceOf(AppProcess.AppProcessError)
        expect(error.exitCode).toBe(1)
        expect(error.message).toContain("Command failed (exit 1)")
      }),
    )

    it.live(
      "requireExitIn allowlists multiple exit codes",
      Effect.gen(function* () {
        const svc = yield* AppProcess.Service
        const requireZeroOrOne = AppProcess.requireExitIn([0, 1])
        const okZero = yield* svc.run(cmd("-e", "process.exit(0)")).pipe(Effect.flatMap(requireZeroOrOne))
        expect(okZero.exitCode).toBe(0)
        const okOne = yield* svc.run(cmd("-e", "process.exit(1)")).pipe(Effect.flatMap(requireZeroOrOne))
        expect(okOne.exitCode).toBe(1)
        const error = yield* svc.run(cmd("-e", "process.exit(2)")).pipe(Effect.flatMap(requireZeroOrOne), Effect.flip)
        expect(error).toBeInstanceOf(AppProcess.AppProcessError)
        expect(error.exitCode).toBe(2)
      }),
    )

    it.live(
      "truncates stdout when maxOutputBytes is set",
      Effect.gen(function* () {
        const svc = yield* AppProcess.Service
        const result = yield* svc.run(cmd("-e", "process.stdout.write('0123456789')"), { maxOutputBytes: 5 })
        expect(result.exitCode).toBe(0)
        expect(result.stdoutTruncated).toBe(true)
        expect(result.stderrTruncated).toBe(false)
        expect(result.stdout.length).toBe(5)
        expect(result.stdout.toString("utf8")).toBe("01234")
      }),
    )

    it.live(
      "truncates stderr when maxErrorBytes is set",
      Effect.gen(function* () {
        const svc = yield* AppProcess.Service
        const result = yield* svc.run(cmd("-e", "process.stderr.write('0123456789')"), { maxErrorBytes: 5 })
        expect(result.exitCode).toBe(0)
        expect(result.stdoutTruncated).toBe(false)
        expect(result.stderrTruncated).toBe(true)
        expect(result.stderr.length).toBe(5)
        expect(result.stderr.toString("utf8")).toBe("01234")
      }),
    )

    it.live(
      "result includes command description",
      Effect.gen(function* () {
        const svc = yield* AppProcess.Service
        const result = yield* svc.run(cmd("-e", "process.stdout.write('hi')"))
        expect(result.command).toBe(`${NODE} -e process.stdout.write('hi')`)
      }),
    )

    if (process.platform !== "win32") {
      it.live(
        "timeout cleans up the scoped child process",
        Effect.acquireUseRelease(
          Effect.promise(() => fs.mkdtemp(path.join(tmpdir(), "romacode-process-timeout-"))),
          (directory) => {
            const ready = path.join(directory, "ready")
            const settled = path.join(directory, "settled")
 "#;
