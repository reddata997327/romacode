//! Rust counterpart of the TypeScript module `romacode/packages/core/test/snapshot.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { $ } from "bun"
//   import { describe, expect } from "bun:test"
//   import fs from "fs/promises"
//   import path from "path"
//   import { Deferred, Effect, Fiber, Layer, Logger } from "effect"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Environment } from "@romacode/core/environment/index"
//   import { Git } from "@romacode/core/git"
//   import { Global } from "@romacode/util/global"
//   import { Location } from "@romacode/core/location"
//   import { AbsolutePath, RelativePath } from "@romacode/core/schema"
//   import { Snapshot } from "@romacode/core/snapshot"
//   import { Hash } from "@romacode/util/hash"
//   import { withTempDir } from "./fixture/tmpdir"
//   import { testEffect } from "./lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("Snapshot", () => {
  testEffect(Layer.empty).live("keeps lazy repository discovery after the first caller is interrupted", () =>
    withTempDir((tmp) =>
      Effect.gen(function* () {
        const project = path.join(tmp.path, "project")
        yield* Effect.promise(async () => {
          await fs.mkdir(project)
          await fs.writeFile(path.join(project, "tracked.txt"), "one\n")
          await initGit(project)
        })

        const git = yield* Git.Service.pipe(Effect.provide(AppNodeBuilder.build(Git.node)))
        const location = yield* Location.Service.pipe(
          Effect.provide(
            AppNodeBuilder.build(Location.boundNode(Location.Ref.make({ directory: AbsolutePath.make(project) }))),
          ),
        )
        const started = yield* Deferred.make<void>()
        const release = yield* Deferred.make<void>()
        let discoveries = 0
        let creations = 0
        const instrumented = Git.Service.of({
          ...git,
          repo: {
            ...git.repo,
            discover: (input) => {
              discoveries++
              return git.repo.discover(input)
            },
            create: (input) =>
              Effect.gen(function* () {
                creations++
                yield* Deferred.succeed(started, undefined)
                yield* Deferred.await(release)
                return yield* git.repo.create(input)
              }),
          },
        })
        const layer = AppNodeBuilder.build(Snapshot.node, [
          Location.node.replace(Layer.succeed(Location.Service, location)),
          Global.node.replace(Global.layerWith({ data: tmp.path, config: path.join(tmp.path, "config") })),
          Git.node.replace(Layer.succeed(Git.Service, instrumented)),
        ])

        yield* Effect.gen(function* () {
          const snapshot = yield* Snapshot.Service
          expect(discoveries).toBe(0)

          const interrupted = yield* snapshot.capture().pipe(Effect.forkChild)
          yield* Deferred.await(started)
          expect(discoveries).toBe(1)
          expect(creations).toBe(1)
          yield* Fiber.interrupt(interrupted)

          const capture = yield* snapshot.capture().pipe(Effect.forkChild)
          expect(discoveries).toBe(1)
          expect(creations).toBe(1)
          yield* Deferred.succeed(release, undefined)
          expect(yield* Fiber.join(capture)).toBeDefined()
          expect(discoveries).toBe(1)
          expect(creations).toBe(1)
        }).pipe(Effect.provide(layer))
      }),
    ),
  )

  testEffect(Layer.empty).live("captures and restores Location-scoped changes", () =>
    withTempDir((tmp) =>
      Effect.gen(function* () {
        const project = path.join(tmp.path, "project")
        const location = path.join(project, "scope")
        yield* Effect.promise(async () => {
          await fs.mkdir(location, { recursive: true })
          await fs.writeFile(path.join(location, "tracked.txt"), "one\n")
          await fs.writeFile(path.join(project, "outside.txt"), "outside\n")
          await initGit(project)
        })

        const layer = snapshotLayer(tmp.path, location)
        yield* Effect.gen(function* () {
          const snapshot = yield* Snapshot.Service
          const before = yield* snapshot.capture()
          expect(before).toBeDefined()
          if (!before) return

          yield* Effect.promise(async () => {
            await fs.writeFile(path.join(location, "tracked.txt"), "two\n")
            await fs.writeFile(path.join(location, "added.txt"), "added\n")
            await fs.writeFile(path.join(project, "outside.txt"), "changed outside\n")
          })
          const after = yield* snapshot.capture()
          expect(after).toBeDefined()
          if (!after) return

          expect(yield* snapshot.files({ from: before, to: after })).toEqual([
            RelativePath.make("scope/added.txt"),
            RelativePath.make("scope/tracked.txt"),
          ])
          const plan = new Map([[RelativePath.make("scope/tracked.txt"), before]])
          yield* snapshot.restore({ files: plan })
          expect(yield* read(path.join(location, "tracked.txt"))).toBe("one\n")
          expect(yield* read(path.join(location, "added.txt"))).toBe("added\n")
          expect(yield* read(path.join(project, "outside.txt"))).toBe("changed outside\n")
        }).pipe(Effect.provide(layer))
      }),
    ),
  )

  testEffect(Layer.empty).live("recovers from a corrupt index and ignores a stale index lock", () =>
    withTempDir((tmp) =>
      Effect.gen(function* () {
        const project = path.join(tmp.path, "project")
        yield* Effect.promise(async () => {
          await fs.mkdir(project)
          await fs.writeFile(path.join(project, "tracked.txt"), "one\n")
          await initGit(project, true)
        })
        yield* Effect.gen(function* () {
          const snapshot = yield* Snapshot.Service
          const before = yield* snapshot.capture()
          const storage = yield* snapshotDirectory(tmp.path)
          yield* Effect.promise(async () => {
            // A process killed mid-write in older releases left a zeroed index and a lock behind.
            await fs.writeFile(path.join(storage, "index"), new Uint8Array(512))
            await fs.writeFile(path.join(storage, "index.lock"), "")
            await fs.writeFile(path.join(project, "tracked.txt"), "two\n")
          })
          const after = yield* snapshot.capture()
          expect(after).toBeDefined()
          if (!before || !after) return
          expect(yield* snapshot.files({ from: before, to: after })).toEqual([RelativePath.make("tracked.txt")])
        }).pipe(Effect.provide(snapshotLayer(tmp.path, project)))
      }),
    ),
  )

  testEffect(Layer.empty).live("captures concurrently from independent processes", () =>
    withTempDir((tmp) =>
      Effect.gen(function* () {
        const project = path.join(tmp.path, "project")
        yield* Effect.promise(async () => {
       "#;
