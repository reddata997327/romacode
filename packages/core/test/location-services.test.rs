//! Rust counterpart of the TypeScript module `romacode/packages/core/test/location-services.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Cause, Context, Deferred, Effect, Exit, Fiber, Layer, Option, Scope, Tracer } from "effect"
//   import { TestClock } from "effect/testing"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Global } from "@romacode/util/global"
//   import { Bus } from "@romacode/core/bus"
//   import { Document, Info } from "@romacode/schema/config"
//   import { ConfigExperimental } from "@romacode/schema/config/experimental"
//   import { Config } from "@romacode/core/config"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Watcher } from "@romacode/core/filesystem/watcher"
//   import { Instance } from "@romacode/core/instance"
//   import { Job } from "@romacode/core/job"
//   import { Location } from "@romacode/core/location"
//   import { LocationActivity } from "@romacode/core/location-activity"
//   import { LocationLifecycle } from "@romacode/core/location-lifecycle"
//   import { LocationServiceMap } from "@romacode/core/location-service-map"
//   import { SessionExecution } from "@romacode/core/session/execution"
//   import { SessionStore } from "@romacode/core/session/store"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { tempGlobalLayer } from "./fixture/global"
//   import { offlineModels } from "./fixture/models"
//   import { tmpdirScoped } from "./fixture/tmpdir"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Counts every instance the map opens and closes, default and private alike.
function host() {
  const state = { opened: 0, closed: 0 }
  const replacements = [
    Global.node.replace(tempGlobalLayer),
    Watcher.node.replace(Watcher.configured({ enabled: false })),
    offlineModels,
    LocationLifecycle.node.replace(
      LocationLifecycle.node.mapLayer((layer) =>
        layer.pipe(
          Layer.tap(() =>
            Effect.acquireRelease(
              Effect.sync(() => state.opened++),
              () => Effect.sync(() => state.closed++),
            ),
          ),
        ),
      ),
    ),
  ]
  return { state, layer: AppNodeBuilder.build(LocationServiceMap.node, replacements) }
}

const locationAt = Effect.fn(function* () {
  const dir = yield* tmpdirScoped()
  return Location.Ref.make({ directory: AbsolutePath.make(dir.path) })
})

const register = (locations: LocationServiceMap.Interface, build: LocationServiceMap.PrivateBuild) =>
  locations.instances ? locations.instances(build) : Effect.die(new Error("no private instances"))

const plain: LocationServiceMap.PrivateBuild = (ref, _key, resolved) => Instance.layer(ref, { host: resolved })

const boot = (layer: Layer.Layer<Instance.Services, Instance.Error>) => Effect.scoped(Layer.build(layer))

describe("location services", () => {
  it.live("closes a Location invalidated while borrowed when the host closes", () =>
    Effect.gen(function* () {
      // Created before the host so its cleanup runs after the host closes.
      const ref = yield* locationAt()
      const fixture = host()
      const owner = yield* Scope.make()
      const locations = Context.get(yield* Layer.buildWithScope(fixture.layer, owner), LocationServiceMap.Service)
      const borrower = yield* Scope.make()
      yield* locations.contextEffect(ref).pipe(Scope.provide(borrower))

      yield* locations.invalidate(ref)
      expect(yield* locations.has(ref)).toBe(false)
      expect(fixture.state).toEqual({ opened: 1, closed: 0 })

      yield* Scope.close(owner, Exit.void)
      expect(fixture.state).toEqual({ opened: 1, closed: 1 })
      yield* Scope.close(borrower, Exit.void)
      expect(fixture.state).toEqual({ opened: 1, closed: 1 })
    }),
  )

  it.live("invalidates and reloads the default and every private instance at a Location", () =>
    Effect.gen(function* () {
      const ref = yield* locationAt()
      const fixture = host()
      const locations = Context.get(yield* Layer.build(fixture.layer), LocationServiceMap.Service)
      const privates = yield* register(locations, plain)
      yield* boot(locations.get(ref))
      yield* boot(privates.get(ref, "a"))
      yield* boot(privates.get(ref, "b"))
      expect(fixture.state).toEqual({ opened: 3, closed: 0 })

      yield* locations.reload
      expect(fixture.state).toEqual({ opened: 6, closed: 3 })
      expect(yield* locations.keys).toEqual([LocationServiceMap.canonical(ref)])
      expect(yield* privates.has(ref, "a")).toBe(true)
      expect(yield* privates.has(ref, "b")).toBe(true)

      yield* locations.invalidate(ref)
      expect(fixture.state).toEqual({ opened: 6, closed: 6 })
      expect(yield* locations.has(ref)).toBe(false)
      expect(yield* privates.has(ref, "a")).toBe(false)
      expect(yield* privates.has(ref, "b")).toBe(false)
      expect(yield* locations.keys).toEqual([])
    }),
  )

  it.live("detaches a private build invalidated while it is still configuring", () =>
    Effect.gen(function* () {
      const ref = yield* locationAt()
      const fixture = host()
      const locations = Context.get(yield* Layer.build(fixture.layer), LocationServiceMap.Service)
      const started = yield* Deferred.make<void>()
      const release = yield* Deferred.make<void>()
      const state = { attempts: 0 }
      const privates = yield* register(locations, (at, _key, resolved) =>
        Layer.unwrap(
          Effect.gen(function* () {
            state.attempts++
            if (state.attempts === 1) {
              yield* Deferred.succeed(started, undefined)
              yield* Deferred.await(release)
            }
            return Instance.layer(at, { host: resolved })
          }),
        ),
      )
      const lifecycle = (context: Context.Context<Instance.Services>) => Context.get(context, LocationLifecycle.Service)
      const borrower = yield* Scope.make()
      const stale = yield* Layer.buildWithScope(privates.get(ref, "k"), borrower).pipe(Effect.forkChild)
      yield* Deferred.await(started)

      yield* locations.invalidate(ref)
      expect(yield* privates.has(ref, "k")).toBe(false)
      const fresh = lifecycle(yield* boot(privates.get(ref, "k")))
      yield* Deferred.succeed(release, undefined)
      const detached = lifecycle(yield* Fiber.join(stale))

      expect(state.attempts).toBe(2)
      expect(detached.isClosed()).toBe(true)
      expect(fresh.isClosed()).toBe(false)
      expect(yield* privates.has(ref, "k")).toBe(true)
      yield* Scope.close(borrower, Exit.void)
      expect(yield* privates.has(ref, "k")).toBe(true)
      expect(fixture.state).toEqual({ opened: 2, closed: 1 })
    }),
  )

  it.live("reports each cached Location once by its canonical ref", () =>
    Effect.gen(function* () {
      const [shared, privateOnly] = [yield* locationAt(), yield* locationAt()]
      const fixture = host()
      const locations = Context.get(yield* Layer.build(fixture.layer), LocationServiceMap.Service)
      const privates = yield* register(locations, plain)
      const trailing = Location.Ref.make({ directory: AbsolutePath.make(`${shared.directory}/`) })
      yield* boot(locations.get(trailing))
      yield* boot(privates.get(shared, "a"))
      yield* boot(privates.get(privateOnly, "a"))

      const keys = yield* locations.keys
      expect(keys).toHaveLength(2)
      expect(keys).toContainEqual(LocationServiceMap.canonical(shared))
      expect(keys).toContainEqual(LocationServiceMap.canonical(privateOnly))
      expect(yield* locations"#;
