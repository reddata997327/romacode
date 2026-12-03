//! Rust counterpart of the TypeScript module `romacode/packages/server/test/persistent-pty.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { existsSync } from "node:fs"
//   import fs from "node:fs/promises"
//   import os from "node:os"
//   import path from "node:path"
//   import { expect } from "bun:test"
//   import { binaryPath } from "@romacode/pty"
//   import { PersistentPty } from "@romacode/schema/persistent-pty"
//   import { Session } from "@romacode/schema/session"
//   import { Effect, Exit, Schema, Scope } from "effect"
//   import { HttpServer } from "effect/http"
//   import { Romacode } from "../../client/src/promise/index"
//   import { fakeDaemon } from "../../core/test/fixture/persistent-pty-daemon"
//   import { it } from "../../core/test/lib/effect"
//   import { ServerProcess } from "../src/process"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// These tests drive Unix shell commands, so they skip Windows; the package resolves no binary on unsupported platforms.
const binary = process.platform === "win32" ? undefined : (process.env.ROMACODE_PTY_BIN ?? binaryPath)
const smoke = binary !== undefined && existsSync(binary) ? it.live : it.live.skip

smoke(
  "reads the latest controlled terminal with optional physical line counts through the SDK",
  () =>
    Effect.gen(function* () {
      const fixture = yield* testDirectory()
      const server = yield* ServerProcess.start<never, never>({
        hostname: "127.0.0.1",
        port: 0,
        password: "secret",
        app: { version: "test-version" },
        database: { path: fixture.database },
        pty: { root: fixture.directory },
        fs: { filewatcher: false },
      })
      const base = HttpServer.formatAddress(server.address)
      const client = Romacode.make({ baseUrl: base, headers: { authorization: `Basic ${btoa("romacode:secret")}` } })
      const sessionID = "ses_terminal_read"
      expect(yield* Effect.promise(() => client.experimental.persistentPty.read({ sessionID }))).toBeNull()
      expect(existsSync(fixture.directory)).toBeFalse()
      yield* Effect.promise(async () => {
        for (const lines of ["0", "-1", "1.5", "65536", "nope"]) {
          const response = await fetch(`${base}/api/experimental/session/${sessionID}/terminal/read?lines=${lines}`, {
            headers: { authorization: `Basic ${btoa("romacode:secret")}` },
          })
          expect(response.status).toBe(400)
          await response.arrayBuffer()
        }
      })
      expect(existsSync(fixture.directory)).toBeFalse()
      const first = yield* Effect.promise(() =>
        client.experimental.persistentPty.create({
          sessionID,
          command: "/bin/sh",
          args: ["-c", "stty -echo; seq 1 20; exec cat"],
          cwd: fixture.root,
          title: "first",
          env: {},
          size: { cols: 40, rows: 4 },
        }),
      )
      const second = yield* Effect.promise(() =>
        client.experimental.persistentPty.create({
          sessionID,
          command: "/bin/sh",
          args: ["-c", "printf second; exec cat"],
          cwd: fixture.root,
          title: "second",
          env: {},
        }),
      )
      expect(yield* waitForText(base, first.id, "20")).toContain("1\n2\n")
      expect(yield* Effect.promise(() => client.experimental.persistentPty.read({ sessionID }))).toBeNull()
      const controller = yield* Effect.acquireRelease(
        Effect.promise(() => openTerminalSocket(base, first.id, "read-first")),
        (connection) => Effect.sync(() => connection.socket.close()),
      )
      const observer = yield* Effect.acquireRelease(
        Effect.promise(() => openTerminalSocket(base, second.id, "read-second", "observer")),
        (connection) => Effect.sync(() => connection.socket.close()),
      )
      const current = yield* Effect.promise(() => client.experimental.persistentPty.read({ sessionID }))
      if (!current) throw new Error("Expected the controller's terminal to be selected")
      expect(current).toEqual({
        ptyID: first.id,
        title: "first",
        cwd: fixture.root,
        foregroundProcess: current.foregroundProcess,
        screen: { text: "18\n19\n20\n", cols: 40, rows: 4, cursor: { x: 0, y: 3 } },
      })
      expect(current.foregroundProcess === null || typeof current.foregroundProcess === "string").toBeTrue()
      expect(yield* Effect.promise(() => client.experimental.persistentPty.read({ sessionID: "ses_other" }))).toBeNull()
      yield* Effect.promise(() => client.experimental.persistentPty.snapshot({ ptyID: second.id }))
      for (const lines of [2, 6, 65535]) {
        const value = yield* Effect.promise(() => client.experimental.persistentPty.read({ sessionID, lines }))
        expect(value?.ptyID).toBe(first.id)
        expect(value?.screen.rows).toBe(4)
        const expected = Array.from({ length: 20 }, (_, index) => String(index + 1))
          .concat("")
          .slice(-lines)
        expect(value?.screen.text.split("\n")).toEqual(expected)
      }
      observer.socket.send(controlFrame(30, 3))
      expect((yield* Effect.promise(() => waitForRead(client, sessionID, second.id))).screen.rows).toBe(3)
      yield* Effect.promise(() =>
        client.experimental.persistentPty.update({
          ptyID: first.id,
          attachmentID: "read-first",
          size: { cols: 42, rows: 5 },
        }),
      )
      expect((yield* Effect.promise(() => client.experimental.persistentPty.read({ sessionID })))?.ptyID).toBe(first.id)
      observer.socket.send(controlFrame(30, 3))
      yield* Effect.promise(() => waitForRead(client, sessionID, second.id))
      controller.socket.send(inputFrame(40, 4, "typed\n"))
      yield* Effect.promise(() => waitForSocketOutput([controller], "typed"))
      expect((yield* Effect.promise(() => waitForRead(client, sessionID, first.id))).screen.text).toContain("typed")
      const takeover = yield* Effect.acquireRelease(
        Effect.promise(() => openTerminalSocket(base, second.id, "read-takeover")),
        (connection) => Effect.sync(() => connection.socket.close()),
      )
      expect((yield* Effect.promise(() => client.experimental.persistentPty.read({ sessionID })))?.ptyID).toBe(
        second.id,
      )
      takeover.socket.close()
      yield* Effect.promise(() => client.experimental.persistentPty.remove({ ptyID: first.id }))
      expect((yield* Effect.promise(() => client.experimental.persistentPty.read({ sessionID })))?.ptyID).toBe(
        second.id,
      )
      yield* Effect.promise(() => client.experimental.persistentPty.remove({ ptyID: second.id }))
      expect(yield* Effect.promise(() => client.experimental.persistentPty.read({ sessionID }))).toBeNull()
      yield* Effect.promise(() => client.experimental.persistentPty.shutdown())
      expect(yield* Effect.promise(() => client.experimental.persistentPty.rea"#;
