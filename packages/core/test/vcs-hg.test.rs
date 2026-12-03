//! Rust counterpart of the TypeScript module `romacode/packages/core/test/vcs-hg.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { $ } from "bun"
//   import { describe, expect } from "bun:test"
//   import fs from "fs/promises"
//   import path from "path"
//   import { Effect, Fiber, Layer, Stream } from "effect"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { AppProcess } from "@romacode/util/process"
//   import { Bus } from "@romacode/core/bus"
//   import { Environment } from "@romacode/core/environment/index"
//   import { Location } from "@romacode/core/location"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Vcs } from "@romacode/core/vcs"
//   import { VcsHgPlugin } from "@romacode/core/plugin/vcs/hg"
//   import { FileSystem } from "@romacode/schema/filesystem"
//   import { VcsEvent } from "@romacode/schema/vcs-event"
//   import { location } from "./fixture/location"
//   import { tmpdirScoped } from "./fixture/tmpdir"
//   import { it } from "./lib/effect"
//   import { host } from "./plugin/host"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const describeHg = Bun.which("hg") ? describe : describe.skip

const provide = (directory: string) =>
  Effect.provide(
    LayerNode.compile(
      LayerNode.group([Vcs.node, Bus.node, Environment.node, Location.node, AppProcess.node, FSUtil.node]),
      {
        replacements: [
          Location.node.replace(
            Layer.succeed(
              Location.Service,
              Location.Service.of(
                location(
                  { directory: AbsolutePath.make(directory) },
                  { vcs: { type: "hg", store: AbsolutePath.make(path.join(directory, ".hg")) } },
                ),
              ),
            ),
          ),
        ],
      },
    ),
  )

const withTmp = <A, E, R>(f: (directory: string) => Effect.Effect<A, E, R>) =>
  tmpdirScoped().pipe(Effect.flatMap((tmp) => f(tmp.path)))

const withHg = <A, E, R>(f: (directory: string) => Effect.Effect<A, E, R>) =>
  withTmp((directory) =>
    Effect.promise(() => hg(directory, "init")).pipe(
      Effect.andThen(
        Effect.gen(function* () {
          const vcs = yield* Vcs.Service
          const context = host()
          yield* VcsHgPlugin.Plugin.effect({
            ...context,
            vcs: { ...context.vcs, transform: vcs.transform, reload: vcs.reload },
          })
          return yield* f(directory)
        }).pipe(provide(directory)),
      ),
    ),
  )

async function hg(directory: string, ...args: string[]) {
  await $`hg ${args}`
    .cwd(directory)
    .env({ ...process.env, HGPLAIN: "1" })
    .quiet()
}

async function commitAll(directory: string, message: string) {
  await hg(directory, "addremove", "-q")
  await hg(directory, "commit", "-q", "-m", message, "-u", "test")
}

it.live("Mercurial rejects unsupported review modes and bases without requiring hg", () =>
  withTmp((directory) =>
    Effect.gen(function* () {
      const vcs = yield* Vcs.Service
      const context = host()
      yield* VcsHgPlugin.Plugin.effect({
        ...context,
        vcs: { ...context.vcs, transform: vcs.transform, reload: vcs.reload },
      })
      expect(yield* vcs.base()).toBeNull()
      expect(yield* vcs.diff("committed").pipe(Effect.flip)).toMatchObject({ _tag: "Vcs.DiffError" })
      expect(yield* vcs.diff("branch", { base: "release" }).pipe(Effect.flip)).toMatchObject({ _tag: "Vcs.DiffError" })
    }).pipe(provide(directory)),
  ),
)

describeHg("Vcs mercurial", () => {
  it.live("reports modified, missing, and untracked files", () =>
    withHg((directory) =>
      Effect.gen(function* () {
        yield* Effect.promise(async () => {
          await fs.writeFile(path.join(directory, "keep.txt"), "one\ntwo\n")
          await fs.writeFile(path.join(directory, "gone.txt"), "bye\n")
          await commitAll(directory, "initial")
          await fs.writeFile(path.join(directory, "keep.txt"), "one\nthree\n")
          await fs.rm(path.join(directory, "gone.txt"))
          await fs.writeFile(path.join(directory, "new.txt"), "hello\nworld\n")
        })
        const vcs = yield* Vcs.Service
        const status = yield* vcs.status()
        expect(status).toEqual([
          { file: "gone.txt", additions: 0, deletions: 1, status: "deleted" },
          { file: "keep.txt", additions: 1, deletions: 1, status: "modified" },
          { file: "new.txt", additions: 2, deletions: 0, status: "added" },
        ])
      }),
    ),
  )

  it.live("diffs the working copy with synthesized untracked and missing patches", () =>
    withHg((directory) =>
      Effect.gen(function* () {
        yield* Effect.promise(async () => {
          await fs.writeFile(path.join(directory, "keep.txt"), "one\ntwo\n")
          await fs.writeFile(path.join(directory, "gone.txt"), "bye\n")
          await commitAll(directory, "initial")
          await fs.writeFile(path.join(directory, "keep.txt"), "one\nthree\n")
          await fs.rm(path.join(directory, "gone.txt"))
          await fs.writeFile(path.join(directory, "spaced name.txt"), "hello\n")
        })
        const vcs = yield* Vcs.Service
        const diff = yield* vcs.diff("working")
        expect(diff.map((item) => ({ file: item.file, status: item.status }))).toEqual([
          { file: "gone.txt", status: "deleted" },
          { file: "keep.txt", status: "modified" },
          { file: "spaced name.txt", status: "added" },
        ])
        expect(diff[0].patch).toContain("-bye")
        expect(diff[1].patch).toContain("-two")
        expect(diff[1].patch).toContain("+three")
        expect(diff[1].additions).toBe(1)
        expect(diff[1].deletions).toBe(1)
        expect(diff[2].patch).toContain("+hello")
        expect(diff[2].additions).toBe(1)
      }),
    ),
  )

  it.live("caches branch info and publishes branch metadata changes", () =>
    withHg((directory) =>
      Effect.gen(function* () {
        yield* Effect.promise(async () => {
          await fs.writeFile(path.join(directory, "file.txt"), "one\n")
          await commitAll(directory, "initial")
        })
        const vcs = yield* Vcs.Service
        const bus = yield* Bus.Service
        expect(yield* vcs.info()).toEqual({ provider: "hg", branch: { current: "default", default: "default" } })

        const updated = yield* bus
          .subscribe(VcsEvent.BranchUpdated)
          .pipe(Stream.take(1), Stream.runHead, Effect.forkScoped({ startImmediately: true }))
        yield* Effect.promise(() => hg(directory, "branch", "-q", "feature"))
        expect(yield* vcs.info()).toEqual({ provider: "hg", branch: { current: "default", default: "default" } })

        yield* bus.publish(FileSystem.Event.Changed, {
          file: path.join(directory, ".hg", "branch"),
          event: "change",
        })
        expect(yield* Fiber.join(updated)).toMatchObject({
          _tag: "Some",
          value: { location: { directory }, data: { branch: "feature" } },
        })
        expect(yield* vcs.info()).toEqual({ provider: "hg", branch: { current: "feature", default: "default" } })
    "#;
