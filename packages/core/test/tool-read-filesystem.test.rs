//! Rust counterpart of the TypeScript module `romacode/packages/core/test/tool-read-filesystem.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import fs from "fs/promises"
//   import path from "path"
//   import { pathToFileURL } from "url"
//   import { Environment } from "@romacode/core/environment/index"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { ReadTool } from "@romacode/core/tool/plugin/read"
//   import { ReadToolFileSystem } from "@romacode/core/tool/read-filesystem"
//   import { CrossSpawnSpawner } from "@romacode/util/cross-spawn-spawner"
//   import { LayerNodePlatform } from "@romacode/util/effect/app-node-platform"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Effect, FileSystem } from "effect"
//   import { ChildProcessSpawner } from "effect/process"
//   import { testEffect } from "./lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(LayerNode.compile(LayerNode.group([CrossSpawnSpawner.node, LayerNodePlatform.filesystem])))
const fixture = Effect.gen(function* () {
  const files = yield* FileSystem.FileSystem
  const spawner = yield* ChildProcessSpawner.ChildProcessSpawner
  const directory = yield* files.makeTempDirectoryScoped()
  return { environment: Environment.makeFiles(Environment.makeLocalDriver(spawner)), files, directory }
})
const absolute = (value: string) => AbsolutePath.make(value)

const synthetic = (size: number, slice: (offset: number, length: number) => Uint8Array, maximum = Infinity) => {
  const calls: { readonly offset: number; readonly length: number }[] = []
  const files: Environment.Files = {
    ...Environment.makeFiles(Environment.makeMemoryDriver()),
    read: (_, range) =>
      Effect.sync(() => {
        if (!range) throw new Error("Expected a range read")
        calls.push(range)
        return {
          info: { type: "file" as const, size, mtimeMs: 0 },
          bytes: slice(range.offset, Math.min(range.length, maximum, size - range.offset)),
        }
      }),
  }
  return {
    calls,
    read: (page: ReadToolFileSystem.PageInput) =>
      ReadToolFileSystem.read(files, absolute(path.resolve("synthetic.txt")), "synthetic.txt", page),
  }
}

describe("ReadToolFileSystem scan ranges", () => {
  for (const sample of [
    { page: { offset: 163_741, limit: 10 }, offset: 163_741, lines: 10, next: 163_751, calls: 7 },
    { page: { offset: -100 }, offset: 163_741, lines: 100, calls: 7 },
    { page: { offset: 163_841 }, offset: 163_741, lines: 100, calls: 7 },
    { page: { offset: 1, limit: 10 }, offset: 1, lines: 10, next: 11, calls: 1 },
  ]) {
    it.effect(`counts reads on a 20 MiB file at offset ${sample.page.offset}`, () =>
      Effect.gen(function* () {
        const line = "x".repeat(127) + "\n"
        const file = synthetic(20 * 1024 * 1024, (offset, length) =>
          Buffer.alloc(length + (offset % 128), line).subarray(offset % 128),
        )
        expect(yield* file.read(sample.page)).toEqual({
          type: "text",
          content: Array.from({ length: sample.lines }, () => line.slice(0, -1)).join("\n"),
          offset: sample.offset,
          lineCount: sample.lines,
          ...(sample.next === undefined ? {} : { next: sample.next }),
        })
        expect(file.calls).toHaveLength(sample.calls)
        expect(file.calls[0]).toEqual({ offset: 0, length: 256 * 1024 })
        expect(file.calls.every((call) => call.length <= 4 * 1024 * 1024)).toBe(true)
      }),
    )
  }

  it.effect("bounds reads to 256 KiB after reaching the requested page", () =>
    Effect.gen(function* () {
      const boundary = 1.25 * 1024 * 1024
      const file = synthetic(boundary + 2 * 256 * 1024 + 5, (offset, length) => {
        const bytes = Buffer.alloc(length, "x")
        if (offset < boundary && offset + length >= boundary) bytes.write("\none\n", boundary - offset - 5)
        return bytes
      })
      // Line 3 is too large for a page, so the page ends before it without reading the rest of it.
      expect(yield* file.read({ offset: 2, limit: 2 })).toEqual({
        type: "text",
        content: "one",
        offset: 2,
        lineCount: 1,
        next: 3,
      })
      // Once the scan reaches line 2 (after the 256 KiB + 1 MiB seek), later reads stay capped at 256 KiB.
      expect(file.calls[0]?.length).toBe(256 * 1024)
      expect(file.calls[1]?.length).toBe(1024 * 1024)
      expect(file.calls.slice(2).every((call) => call.length <= 256 * 1024)).toBe(true)
    }),
  )

  it.effect("keeps scan requests at least 256 KiB after a short read", () =>
    Effect.gen(function* () {
      const content = Buffer.from("x\n".repeat(4_000) + "target\n")
      const file = synthetic(content.length, (offset, length) => content.subarray(offset, offset + length), 1_024)
      expect(yield* file.read({ offset: 4_001, limit: 1 })).toEqual({
        type: "text",
        content: "target",
        offset: 4_001,
        lineCount: 1,
      })
      // Every non-EOF scan read requests the remaining file (never shrinking to 4 KiB after a 1 KiB short read).
      expect(
        file.calls.every((call) => call.offset + call.length === content.length || call.length >= 256 * 1024),
      ).toBe(true)
    }),
  )
})

describe("ReadTool text serialization", () => {
  const cases: {
    name: string
    content: string
    page: ReadToolFileSystem.PageInput
    output: ReadToolFileSystem.TextPage
    model: string
  }[] = [
    {
      name: "reads a partial GIF signature as text",
      content: "GIF8 is text",
      page: {},
      output: { type: "text", content: "GIF8 is text", offset: 1, lineCount: 1 },
      model: "Read file lines.txt, lines 1-1\n1: GIF8 is text",
    },
    {
      name: "preserves a selected trailing blank line before continuation",
      content: "alpha\n\nomega\n",
      page: { offset: 1, limit: 2 },
      output: { type: "text", content: "alpha\n", offset: 1, lineCount: 2, next: 3 },
      model: "Read file lines.txt, lines 1-2\n1: alpha\n2: \n[Output truncated. Continue reading with offset: 3]",
    },
    {
      name: "preserves multiple selected trailing blank lines at a noninitial offset",
      content: "before\nalpha\n\n\nomega\n",
      page: { offset: 2, limit: 3 },
      output: { type: "text", content: "alpha\n\n", offset: 2, lineCount: 3, next: 5 },
      model: "Read file lines.txt, lines 2-4\n2: alpha\n3: \n4: \n[Output truncated. Continue reading with offset: 5]",
    },
    {
      name: "preserves a selected trailing blank line at EOF",
      content: "alpha\n\n",
      page: { limit: 2 },
      output: { type: "text", content: "alpha\n", offset: 1, lineCount: 2 },
      model: "Read file lines.txt, lines 1-2\n1: alpha\n2: ",
    },
    {
      name: "preserves internal blank lines in a page",
      content: "alpha\n\nomega\n",
      page: { limit: 3 },
      output: { type: "text", content: "alpha\n\nomega", off"#;
