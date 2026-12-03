//! Rust counterpart of the TypeScript module `romacode/packages/core/test/location-layer.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { FileSystem } from "@romacode/core/filesystem"
//   import fs from "fs/promises"
//   import path from "path"
//   import { describe, expect } from "bun:test"
//   import { Event } from "@romacode/schema/config"
//   import { Money } from "@romacode/schema/money"
//   import {
//   import { TestClock } from "effect/testing"
//   import { Agent } from "@romacode/core/agent"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Global } from "@romacode/util/global"
//   import { LocationServiceMap, type LocationServices } from "@romacode/core/location-services"
//   import { LocationActivity } from "@romacode/core/location-activity"
//   import { Location } from "@romacode/core/location"
//   import { LocationLifecycle } from "@romacode/core/location-lifecycle"
//   import { Config } from "@romacode/core/config"
//   import { LocationWatcher } from "@romacode/core/filesystem/location-watcher"
//   import { Plugin } from "@romacode/core/plugin"
//   import { Model } from "@romacode/core/model"
//   import { Project } from "@romacode/core/project"
//   import { PluginHooks } from "@romacode/core/plugin/hooks"
//   import { Provider } from "@romacode/core/provider"
//   import { AbsolutePath } from "@romacode/core/schema"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(
  AppNodeBuilder.build(LayerNode.group([Database.node, Bus.node, LocationServiceMap.node]), [
    Global.node.replace(tempGlobalLayer),
    offlineModels,
  ]),
)
const activityLocations = Layer.effect(
  LocationServiceMap.Service,
  makeLocationServiceMap(
    (ref) =>
      // LocationActivity reads each location's config during its sweep.
      // oxlint-disable-next-line typescript-eslint/no-unsafe-type-assertion
      Layer.merge(
        Layer.succeed(
          Location.Service,
          Location.Service.of({
            directory: ref.directory,
            workspaceID: ref.workspaceID,
            project: { id: Project.ID.global, directory: ref.directory, canonical: ref.directory },
          }),
        ),
        Config.testLayer(),
      ) as unknown as Layer.Layer<LocationServices, FileSystem.DirectoryNotFoundError>,
    { idleTimeToLive: Duration.infinity },
  ),
)
const itWithActivity = testEffect(
  AppNodeBuilder.build(LayerNode.group([Database.node, Bus.node, LocationServiceMap.node, LocationActivity.node]), [
    LocationServiceMap.node.replace(activityLocations),
  ]),
)

describe("LocationServiceMap", () => {
  for (const failure of ["file", "permissions"] as const) {
    for (const invalidate of [false, true]) {
      // The file-path fixture boots on Windows rather than failing during
      // discovery. Windows does not enforce POSIX directory modes, and root bypasses them.
      const test =
        (failure === "file" && process.platform === "win32") ||
        (failure === "permissions" && (process.platform === "win32" || process.getuid?.() === 0))
          ? it.live.skip
          : it.live
      test(`retries after repairing ${failure}${invalidate ? " with explicit invalidation" : ""}`, () =>
        Effect.gen(function* () {
          const dir = yield* tmpdirScoped()
          const directory = path.join(dir.path, "repaired")
          const ref = Location.Ref.make({ directory: AbsolutePath.make(directory) })
          const locations = yield* LocationServiceMap.Service
          const load = Location.Service.pipe(Effect.provide(locations.get(ref)), Effect.scoped)

          if (failure === "file") yield* Effect.promise(() => fs.writeFile(directory, "file"))
          if (failure === "permissions") {
            yield* Effect.promise(() => fs.mkdir(directory, { mode: 0o000 }))
            yield* Effect.addFinalizer(() => Effect.promise(() => fs.chmod(directory, 0o755)))
          }
          const first = yield* Effect.exit(load)
          expect(Exit.isFailure(first)).toBe(true)
          if (!invalidate) expect(yield* locations.contextEffectOption(ref).pipe(Effect.scoped)).toEqual(Option.none())

          if (failure === "file") {
            yield* Effect.promise(() => fs.rm(directory))
            yield* Effect.promise(() => fs.mkdir(directory))
          }
          if (failure === "permissions") yield* Effect.promise(() => fs.chmod(directory, 0o755))
          expect((yield* Effect.promise(() => fs.stat(directory))).isDirectory()).toBe(true)
          if (invalidate) yield* locations.invalidate(ref)
          const repaired = yield* Effect.exit(load)
          expect(Exit.isSuccess(repaired)).toBe(true)
          // A successful graph remains cached after its last borrower releases.
          expect(yield* load).toBe(yield* repaired)
        }))
    }
  }

  for (const failure of ["file", "missing"] as const) {
    // A file-path Location boots on Windows; the missing directory covers it there.
    const test = failure === "file" && process.platform === "win32" ? it.live.skip : it.live
    test(`keeps the repaired graph after concurrent ${failure} failures release`, () =>
      Effect.gen(function* () {
        const dir = yield* tmpdirScoped()
        const directory = path.join(dir.path, "concurrent")
        const ref = Location.Ref.make({ directory: AbsolutePath.make(directory) })
        const locations = yield* LocationServiceMap.Service
        if (failure === "file") yield* Effect.promise(() => fs.writeFile(directory, "file"))

        const scopes = yield* Effect.forEach(Array.from({ length: 8 }), () =>
          Effect.acquireRelease(Scope.make(), (scope) => Scope.close(scope, Exit.void)),
        )
        const failures = yield* Effect.forEach(
          scopes,
          (scope) => locations.contextEffect(ref).pipe(Scope.provide(scope), Effect.exit),
          { concurrency: "unbounded" },
        )
        expect(failures.every(Exit.isFailure)).toBe(true)
        if (failure === "file") yield* Effect.promise(() => fs.rm(directory))
        yield* Effect.promise(() => fs.mkdir(directory))
        const repaired = yield* locations.contextEffect(ref)

        yield* Effect.forEach(scopes, (scope) => Scope.close(scope, Exit.void))
        expect(yield* locations.contextEffect(ref)).toBe(repaired)
        expect(Option.getOrThrow(yield* locations.contextEffectOption(ref))).toBe(repaired)
      }))
  }

  for (const disposition of ["retry", "invalidate", "interrupt"] as const) {
    testEffect(Layer.empty).live(
      disposition === "invalidate"
        ? "does not let an invalidated boot failure evict its replacement"
        : disposition === "interrupt"
          ? "finishes a failed boot after its acquisition scopes close"
          : "shares a failed boot across acquisition APIs and retries",
      () =>
        Effect.gen(function* () {
          const entered = yield* Deferred.make<void>()
          const release = yield* Deferred.make<void>()
          const builds = { started: 0 }
          const finalized: number[] = []
          const layer = AppNodeBuilder.build(LayerNode.group([Database.node, Bus.node, LocationServiceMap.node]), [
            Global.node.replace(tempGlobalLayer),
            offlineModels,
            LocationWatcher.node.replace(
              LocationWatcher.node.mapLayer((layer) =>
                layer.pipe(
                  Layer.tap(() =>
                    Effect.gen(function*"#;
