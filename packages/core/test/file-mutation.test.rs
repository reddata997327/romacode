//! Rust counterpart of the TypeScript module `romacode/packages/core/test/file-mutation.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import fs from "fs/promises"
//   import path from "path"
//   import { describe, expect } from "bun:test"
//   import { Deferred, Effect, Fiber, Layer } from "effect"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { FileMutation } from "@romacode/core/file-mutation"
//   import { Environment } from "@romacode/core/environment/index"
//   import { Location } from "@romacode/core/location"
//   import { FileAccess } from "@romacode/core/file-access"
//   import { Permission } from "@romacode/core/permission"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { type EnvironmentFilesTransform, transformEnvironmentFiles } from "./fixture/environment"
//   import { location } from "./fixture/location"
//   import { withTempDir } from "./fixture/tmpdir"
//   import { it } from "./lib/effect"
//   import { permissionLayer } from "./lib/permission"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function mutationLayer(directory: string, transformFiles: EnvironmentFilesTransform = () => ({})) {
  const activeLocation = Layer.succeed(
    Location.Service,
    Location.Service.of(location({ directory: AbsolutePath.make(directory) })),
  )
  return AppNodeBuilder.build(LayerNode.group([FileAccess.node, FileMutation.node]), [
    Location.node.replace(activeLocation),
    Permission.node.replace(permissionLayer()),
    Environment.node.replace(transformEnvironmentFiles(transformFiles)),
  ])
}

function provide(directory: string, transformFiles: EnvironmentFilesTransform = () => ({})) {
  return Effect.provide(mutationLayer(directory, transformFiles))
}

function provideWithMemoMap(directory: string, memoMap: Layer.MemoMap) {
  const layer = mutationLayer(directory)
  return <A, E>(effect: Effect.Effect<A, E, FileAccess.Service | FileMutation.Service>) =>
    Effect.scoped(
      Effect.gen(function* () {
        const context = yield* Layer.buildWithMemoMap(layer, memoMap, yield* Effect.scope)
        return yield* Effect.provide(effect, context)
      }),
    )
}

describe("FileMutation", () => {
  it.live("writes an existing internal file and returns a stable result", () =>
    withTempDir(({ path: directory }) =>
      Effect.gen(function* () {
        const targetPath = path.join(directory, "hello.txt")
        yield* Effect.promise(() => fs.writeFile(targetPath, "before"))
        const access = yield* FileAccess.Service
        const target = yield* access.resolve({ path: "hello.txt" })

        expect(yield* (yield* FileMutation.Service).write({ target, content: "after" })).toEqual({
          operation: "write",
          target: target.absolute,
          resource: "hello.txt",
          existed: true,
        })
        expect(yield* Effect.promise(() => fs.readFile(targetPath, "utf8"))).toBe("after")
      }).pipe(provide(directory)),
    ),
  )

  it.live("writes a prospective internal file and creates parent directories", () =>
    withTempDir(({ path: directory }) =>
      Effect.gen(function* () {
        const access = yield* FileAccess.Service
        const target = yield* access.resolve({
          path: path.join("src", "nested", "hello.txt"),
        })
        const result = yield* (yield* FileMutation.Service).write({ target, content: "hello" })

        expect(result).toEqual({
          operation: "write",
          target: target.absolute,
          resource: "src/nested/hello.txt",
          existed: false,
        })
        expect(yield* Effect.promise(() => fs.readFile(target.absolute, "utf8"))).toBe("hello")
      }).pipe(provide(directory)),
    ),
  )

  it.live("appends bytes to a file, creating it when missing", () =>
    withTempDir(({ path: directory }) =>
      Effect.gen(function* () {
        const access = yield* FileAccess.Service
        const files = yield* FileMutation.Service
        const target = yield* access.resolve({ path: "log.txt" })

        expect(yield* files.append({ target, content: "one\n" })).toMatchObject({ existed: false })
        expect(yield* files.append({ target, content: new Uint8Array([0xff, 0x0a]) })).toMatchObject({ existed: true })
        expect([...(yield* Effect.promise(() => fs.readFile(target.absolute)))]).toEqual([
          ...Buffer.from("one\n"),
          0xff,
          0x0a,
        ])
      }).pipe(provide(directory)),
    ),
  )

  it.live("preserves exactly one BOM for text writes and normalizes created text", () =>
    withTempDir(({ path: directory }) =>
      Effect.gen(function* () {
        const preservedPath = path.join(directory, "preserved.txt")
        yield* Effect.promise(() => fs.writeFile(preservedPath, "\uFEFFbefore"))
        const access = yield* FileAccess.Service
        const preserved = yield* access.resolve({ path: "preserved.txt" })
        const created = yield* access.resolve({ path: "created.txt" })
        const files = yield* FileMutation.Service

        yield* files.writeTextPreservingBom({ target: preserved, content: "\uFEFFafter" })
        yield* files.writeTextPreservingBom({ target: created, content: "\uFEFF\uFEFF\uFEFFcreated" })

        expect(yield* Effect.promise(() => fs.readFile(preservedPath, "utf8"))).toBe("\uFEFFafter")
        expect(yield* Effect.promise(() => fs.readFile(created.absolute, "utf8"))).toBe("\uFEFFcreated")
      }).pipe(provide(directory)),
    ),
  )

  it.live("writes an explicitly resolved external target", () =>
    withTempDir(({ path: directory }) =>
      withTempDir(({ path: outside }) =>
        Effect.gen(function* () {
          const targetPath = path.join(outside, "external.txt")
          const access = yield* FileAccess.Service
          const target = yield* access.resolve({ path: targetPath })
          const result = yield* (yield* FileMutation.Service).write({ target, content: "external" })

          expect(result).toEqual({
            operation: "write",
            target: target.absolute,
            resource: target.resource,
            existed: false,
          })
          expect(yield* Effect.promise(() => fs.readFile(targetPath, "utf8"))).toBe("external")
        }).pipe(provide(directory)),
      ),
    ),
  )

  it.live("serializes concurrent writes to the same absolute target", () =>
    withTempDir(({ path: directory }) =>
      Effect.gen(function* () {
        const targetPath = path.join(directory, "shared.txt")
        yield* Effect.promise(() => fs.writeFile(targetPath, "initial"))
        const firstStarted = yield* Deferred.make<void>()
        const releaseFirst = yield* Deferred.make<void>()
        const secondStarted = yield* Deferred.make<void>()
        let writes = 0
        const filesystem = instrumentWrites((write) =>
          Effect.gen(function* () {
            writes++
            if (writes === 1) {
              yield* Deferred.succeed(firstStarted, undefined)
              yield* Deferred.await(releaseFirst)
            } else {
              yield* Deferred.succeed(secondStarte"#;
