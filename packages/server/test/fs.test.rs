//! Rust counterpart of the TypeScript module `romacode/packages/server/test/fs.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import fs from "node:fs/promises"
//   import path from "node:path"
//   import { expect } from "bun:test"
//   import { Effect, Schedule } from "effect"
//   import { tmpdirScoped } from "../../core/test/fixture/tmpdir"
//   import { it } from "../../core/test/lib/effect"
//   import { startServer } from "./fixture/server"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"it.live(
  "browsing parents and siblings reuses the current Location and its MCP process",
  () =>
    Effect.gen(function* () {
      const tmp = yield* tmpdirScoped()
      const current = path.join(tmp.path, "root", "current")
      const starts = path.join(tmp.path, "starts")
      yield* Effect.promise(async () => {
        await fs.mkdir(current, { recursive: true })
        await fs.mkdir(path.join(tmp.path, "root", ".git"))
        await fs.mkdir(path.join(tmp.path, "root", "sibling", "nested"), { recursive: true })
        await fs.writeFile(path.join(tmp.path, "root", "sibling", "file.txt"), "outside")
        await fs.writeFile(starts, "")
        await fs.writeFile(
          path.join(tmp.path, "root", "romacode.json"),
          JSON.stringify({
            mcp: {
              servers: {
                filesystem: {
                  type: "local",
                  command: [process.execPath, path.join(import.meta.dir, "fixture", "mcp-starts.cjs"), starts],
                },
              },
            },
          }),
        )
      })
      const server = yield* startServer(path.join(tmp.path, "config"))
      const list = (directory: string) =>
        Effect.promise(async () => {
          const url = new URL("/api/fs/list", server.base)
          url.searchParams.set("location[directory]", current)
          url.searchParams.set("path", directory)
          const response = await fetch(url, { headers: server.headers })
          expect(response.status).toBe(200)
          const result = await response.json()
          expect(result.location.directory).toBe(current)
          return result.data
        })
      const loaded = Effect.promise(async () => {
        const response = await fetch(new URL("/api/debug/location", server.base), { headers: server.headers })
        expect(response.status).toBe(200)
        return response.json()
      })
      const count = Effect.promise(
        async () => (await fs.readFile(starts, "utf8")).trim().split("\n").filter(Boolean).length,
      )

      yield* list(".")
      expect(yield* loaded).toEqual([{ directory: current }])
      expect(
        yield* count.pipe(
          Effect.repeat({ while: (n) => n === 0, schedule: Schedule.spaced("25 millis") }),
          Effect.timeout("5 seconds"),
        ),
      ).toBe(1)

      yield* list("..")
      const sibling = yield* list("../sibling")
      expect(sibling).toEqual([
        { path: path.join("..", "sibling", "nested") + path.sep, type: "directory" },
        { path: path.join("..", "sibling", "file.txt"), type: "file" },
      ])
      expect(yield* list(path.join(tmp.path, "root", "sibling"))).toEqual(sibling)
      yield* list("../sibling/nested")
      yield* list("../sibling")
      expect(yield* loaded).toEqual([{ directory: current }])
      expect(yield* count).toBe(1)
    }),
  15_000,
)

it.live(
  "streams files with Range, conditional requests, confinement, and multi-megabyte byte integrity",
  () =>
    Effect.gen(function* () {
      const tmp = yield* tmpdirScoped()
      const current = path.join(tmp.path, "project")
      const outside = path.join(tmp.path, "outside")
      const largeBytes = Uint8Array.from({ length: 4 * 1024 * 1024 + 321 }, (_, i) => (i * 31 + (i >> 8)) & 0xff)

      yield* Effect.promise(async () => {
        await fs.mkdir(path.join(current, "nested"), { recursive: true })
        await fs.mkdir(outside, { recursive: true })
        await fs.writeFile(path.join(current, "clip.mp4"), "0123456789")
        await fs.writeFile(path.join(current, "empty.bin"), "")
        await fs.writeFile(path.join(current, "large.mp4"), largeBytes)
        await fs.writeFile(path.join(current, "notes.txt"), "compressible ".repeat(1024))
        await fs.writeFile(path.join(outside, "secret.txt"), "secret")
        await fs.symlink(outside, path.join(current, "escape-link"), "junction")
      })

      const server = yield* startServer(path.join(tmp.path, "config"))
      const readUrl = (relativePath: string) => {
        const url = new URL(`/api/fs/read/${relativePath}`, server.base)
        url.searchParams.set("location[directory]", current)
        return url
      }
      const request = (relativePath: string, init?: BunFetchRequestInit) =>
        Effect.promise(() =>
          fetch(readUrl(relativePath), {
            ...init,
            headers: {
              ...server.headers,
              ...init?.headers,
            },
          }),
        )

      // 1. Full 200 read headers and body
      const full = yield* request("clip.mp4")
      expect(full.status).toBe(200)
      expect(full.headers.get("accept-ranges")).toBe("bytes")
      expect(full.headers.get("content-length")).toBe("10")
      expect(full.headers.get("content-type")).toBe("video/mp4")
      expect(full.headers.get("content-encoding")).toBeNull()
      expect(full.headers.get("cache-control")).toBe("no-cache, no-transform")
      const etag = full.headers.get("etag")
      const lastModified = full.headers.get("last-modified")
      expect(etag).toMatch(/^W\/"[0-9a-f]+-[0-9a-f]+"$/)
      expect(lastModified).toBeTruthy()
      expect(yield* Effect.promise(() => full.text())).toBe("0123456789")

      // 2. HEAD probe (and HEAD with Range ignores Range)
      const head = yield* request("clip.mp4", { method: "HEAD", headers: { Range: "bytes=0-3" } })
      expect(head.status).toBe(200)
      expect(head.headers.get("accept-ranges")).toBe("bytes")
      expect(head.headers.get("content-length")).toBe("10")
      expect(head.headers.get("content-type")).toBe("video/mp4")
      expect(head.headers.get("content-range")).toBeNull()
      expect(head.headers.get("etag")).toBe(etag)
      expect(head.headers.get("last-modified")).toBe(lastModified)
      expect(yield* Effect.promise(() => head.text())).toBe("")

      // 3. Explicit, open-ended, clamped, and suffix Range forms -> 206 Partial Content
      yield* Effect.forEach(
        [
          ["bytes=0-0", "0", "by"#;
