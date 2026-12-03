//! Rust counterpart of the TypeScript module `romacode/packages/core/test/shell-daemon.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { existsSync, readdirSync, realpathSync } from "node:fs"
//   import { appendFile, mkdir, rm, utimes, writeFile } from "node:fs/promises"
//   import path from "node:path"
//   import { Context, Effect, Fiber, Layer } from "effect"
//   import { TestClock } from "effect/testing"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { PersistentPty } from "@romacode/core/persistent-pty"
//   import { Config } from "@romacode/core/config"
//   import { Environment } from "@romacode/core/environment/index"
//   import { Location } from "@romacode/core/location"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Shell } from "@romacode/core/shell"
//   import { Bus } from "@romacode/core/bus"
//   import { Global } from "@romacode/util/global"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { AppProcess } from "@romacode/util/process"
//   import { hostEnvironmentLayer } from "./fixture/environment"
//   import { tempGlobalLayer } from "./fixture/global"
//   import { location, tempLocationLayer } from "./fixture/location"
//   import { disabledPersistentPtyLayer } from "./fixture/persistent-pty"
//   import { daemonShells, until } from "./fixture/shell-daemon"
//   import { tmpdirScoped } from "./fixture/tmpdir"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const windows = process.platform === "win32"

const lines = (count: number) => Array.from({ length: count }, (_, index) => `line ${index + 1}\n`).join("")

describe("Shell on the process daemon", () => {
  it.live("runs a command with the server's environment, an absolute cwd and its metadata", () =>
    Effect.gen(function* () {
      const env = yield* daemonShells()
      yield* Effect.promise(() => mkdir(path.join(env.directory, "sub")))
      process.env.ROMACODE_TEST_REMOVED = "1"
      yield* Effect.addFinalizer(() => Effect.sync(() => delete process.env.ROMACODE_TEST_REMOVED))
      yield* env.withShell(env.directory, (shell) =>
        Effect.gen(function* () {
          const info = yield* shell.create(
            {
              shell: "/bin/sh",
              command: "echo hi",
              cwd: "sub",
              timeout: 60_000,
              metadata: { sessionID: "ses_test" },
            },
            (invocation) =>
              Effect.sync(() => {
                delete invocation.env.ROMACODE_TEST_REMOVED
                invocation.env.ROMACODE_TEST_UNSET = undefined
              }),
          )
          const [request] = env.created()
          expect(request).toMatchObject({
            program: "/bin/sh",
            args: ["-c", "echo hi"],
            cwd: path.join(env.directory, "sub"),
            output_path: info.file,
            metadata: {
              id: info.id,
              command: "echo hi",
              shell: "/bin/sh",
              location: { directory: env.directory },
              metadata: { sessionID: "ses_test" },
              timeoutDeadline: expect.any(Number),
            },
          })
          expect(request?.env).toMatchObject({ TERM: "xterm-256color", ROMACODE_TERMINAL: "1" })
          expect(request?.env).not.toHaveProperty("ROMACODE_TEST_REMOVED")
          expect(request?.env).not.toHaveProperty("ROMACODE_TEST_UNSET")
          expect(info).toMatchObject({ status: "running", pid: 1001, cwd: path.join(env.directory, "sub") })
          expect(env.spawned()).toBe(0)

          env.daemon.output(1, "first\nsecond")
          expect(yield* shell.output(info.id)).toEqual({
            output: "first\nsecond",
            cursor: 12,
            size: 12,
            truncated: false,
          })
          expect(yield* shell.output(info.id, { cursor: 6, limit: 3 })).toEqual({
            output: "sec",
            cursor: 9,
            size: 12,
            truncated: false,
          })
          expect(yield* shell.output(info.id, { cursor: Number.MAX_SAFE_INTEGER })).toEqual({
            output: "",
            cursor: 12,
            size: 12,
            truncated: false,
          })
          expect((yield* shell.list()).map((item) => item.id)).toEqual([info.id])

          env.daemon.exit(1, 0)
          expect(yield* shell.result(info)).toMatchObject({
            info: { status: "exited", exit: 0, time: { completed: expect.any(Number) } },
            capture: { output: "first\nsecond", truncated: false },
          })
          expect(yield* shell.list()).toEqual([])
        }),
      )
    }),
  )

  it.live("pages shell output at UTF-8 boundaries with byte cursors", () =>
    Effect.gen(function* () {
      const env = yield* daemonShells()
      yield* env.withShell(env.directory, (shell) =>
        Effect.gen(function* () {
          const info = yield* shell.create({ shell: "/bin/sh", command: "pages" })
          const prefix = "a".repeat(65535)
          for (const char of ["é", "€", "😀"]) {
            const text = `${prefix}${char}\uFEFFz`
            yield* Effect.promise(() => writeFile(info.file, text))
            const page = yield* shell.output(info.id)
            expect(page.cursor).toBe(prefix.length)
            expect(page.size).toBe(Buffer.byteLength(text))
            const rest = yield* shell.output(info.id, { cursor: page.cursor })
            expect(page.output + rest.output).toBe(text)
            expect(rest.cursor).toBe(page.size)
            const tiny = yield* shell.output(info.id, { cursor: page.cursor, limit: 1 })
            expect(tiny).toEqual({
              output: char,
              cursor: page.cursor + Buffer.byteLength(char),
              size: page.size,
              truncated: false,
            })
            const tail = yield* shell.output(info.id, { cursor: page.cursor + 1 })
            expect(tail.output).toBe("\uFEFFz")
            expect(tail.cursor).toBe(page.size)
          }
          expect(yield* shell.output(info.id, { cursor: 65536, limit: 0 })).toMatchObject({ output: "", cursor: 65536 })
        }),
      )
    }),
  )

  it.live("retries an incomplete live character and consumes malformed bytes at exit", () =>
    Effect.gen(function* () {
      const env = yield* daemonShells()
      yield* env.withShell(env.directory, (shell) =>
        Effect.gen(function* () {
          const info = yield* shell.create({ shell: "/bin/sh", command: "partial" })
          yield* Effect.promise(() => writeFile(info.file, Buffer.from([0xff, 0xf0, 0x9f])))
          const page = yield* shell.output(info.id)
          expect(page).toEqual({ output: "�", cursor: 1, size: 3, truncated: false })
          expect(yield* shell.output(info.id, { cursor: page.cursor, limit: 1 })).toMatchObject({
            output: "",
            cursor: 1,
          })
          yield* Effect.promise(() => appendFile(info.file, Buffer.from([0x98, 0x80, 0xe0, 0x80, 0xe2])))
          const rest = yield* shell.output(info.id, { cursor: page.cursor })
          expect(rest).toEqual({ output: "😀��", cursor: 7, size: 8, truncated: false })
          env.daemon.exit(1, 0)
          yield* shell.wait(info.id)
          expect(yield* shell.output(info.id, { cursor: rest.cursor })).toEqual({
            output: "�",
            cursor: 8,
            size: 8,
            truncated: false,
          })
        }),
      )
    }),
  )

  it.live("counts lines like the spawner and reads only w"#;
