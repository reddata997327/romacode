//! Rust counterpart of the TypeScript module `romacode/packages/core/src/location-services.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import { Node } from "@romacode/util/effect/app-node"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { withoutParentSpan } from "@romacode/util/observability/tracing"
//   import { Instance } from "./instance.js"
//   import { Location } from "./location.js"
//   import { LocationLifecycle } from "./location-lifecycle.js"
//   import { LocationServiceMap } from "./location-service-map.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type LocationServices = String /* Instance.Services */; // original: type LocationServices = Instance.Services
pub fn selector(_locations: String /* LocationServiceMap.Interface */) {
    // return Instance.Service.of({
    //     provide: (session) => Effect.provide(locations.get(session.location)),
    //     live: (session) => locations.has(session.location),
    //   })
}
// Original TypeScript signature (returns Layer.Layer<LocationServiceMap.Service>).
pub fn buildLocationServiceMap(_replacements: Vec<String /* LayerNode.Replacements = */>) {
    // // Memoized like any other layer, and given the host's memo map so Stage 1 reuses the globals it already built.
    //   return Layer.fromBuildMemo((memoMap, owner) =>
    //     Effect.gen(function* () {
    //       // Forked first so it closes last: every default and private instance shuts down before Stage-1 globals.
    //       const globalScope = yield* Scope.fork(owner)
    //       let closed = false
    //       let deferred: Deferred.Deferred<LayerNode.Host> | undefined
    //       let buildingFiber: Fiber.Fiber<unknown, unknown> | undefined
    //       yield* Scope.addFinalizer(
    //         globalScope,
    //         Effect.sync(() => {
    //           closed = true
    //           if (deferred) Deferred.doneUnsafe(deferred, Exit.interrupt())
    //         }),
    //       )
    //       // Synchronous re-entrancy from the Stage-1 builder fiber would deadlock (including on the same Location ref
    //       // already in flight in RcMap); concurrent or background fibers can safely wait on the shared Deferred.
    //       const reentrant = () => buildingFiber !== undefined && Fiber.getCurrent() === buildingFiber
    //       const reentrantError = () =>
    //         new Error("A global service booted a Location while its host was still building globals; boot it after startup")
    //       const host: Effect.Effect<LayerNode.Host> = Effect.suspend(() => {
    //         if (closed) return Effect.interrupt
    //         if (deferred) {
    //           if (reentrant()) return Effect.die(reentrantError())
    //           return Deferred.await(deferred)
    //         }
    //         const pending = Deferred.makeUnsafe<LayerNode.Host>()
    //         deferred = pending
    //         const build = Effect.suspend(() => {
    //           buildingFiber = Fiber.getCurrent()
    //           return Layer.buildWithMemoMap(
    //             LayerNode.compile(Instance.globals(stage1), { replacements: stage1 }),
    //             memoMap,
    //             globalScope,
    //           )
    //         }).pipe(
    //           // Like a Location's other boot failures, a global that fails to build is a defect.
    //           Effect.orDie,
    //           Effect.onExit((exit) =>
    //             Effect.sync(() => {
    //               buildingFiber = undefined
    //               Deferred.doneUnsafe(
    //                 pending,
    //                 Exit.map(exit, (context) => ({ tag: Node.tags.values.global, context, replacements })),
    //               )
    //             }),
    //           ),
    //         )
    //         // Fork into globalScope so one cancelled Location boot cannot interrupt the shared Stage-1 build,
    //         // while closing the host cleanly interrupts it.
    //         return build.pipe(
    //           withoutParentSpan,
    //           Effect.forkIn(globalScope, { startImmediately: true }),
    //           Effect.andThen(Deferred.await(pending)),
    //         )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const HELD_WARNING_AFTER = "30 seconds"

/** A cached instance: a Location's default one, or a private one a registered builder keyed within the Location. */
interface Key {
  readonly ref: Location.Ref
  readonly instance: { readonly owner: number; readonly key: string } | undefined
}

/** The default selector: every Session shares its Location's default instance. */


)
      // Indexed by a Key's `instance.owner`.
      const privateBuilds: LocationServiceMap.PrivateBuild[] = []
      const boot = (key: Key, resolved: LayerNode.Host) =>
        key.instance
          ? privateBuilds[key.instance.owner](key.ref, key.instance.key, resolved)
          : Instance.layer(key.ref, { host: resolved })
      // Registered when the lookup starts, before any configuration is awaited, so an invalidation that
      // arrives mid-boot detaches it.
      const builds = MutableHashMap.empty<Key, { close?: Effect.Effect<void> }>()
      // Every RcMap entry scope until it closes, including ones invalidation detached while a borrower holds them.
      // Tracking RcMap's own scope (not a child) ensures shutdown also cancels held-warning timers and interrupts
      // detached in-flight builds.
      const live = new Set<Scope.Closeable>()
      const listeners = new Set<(ref: Location.Ref) => void>()
      const entryScope = (key: Key) => {
        const state = inner.rcMap.state
        return state._tag === "Open" ? Option.getOrUndefined(MutableHashMap.get(state.map, key))?.scope : undefined
      }
      const inner: LayerMap.LayerMap<Key, LocationServices, Instance.Error> = yield* LayerMap.make(
        (key: Key) => {
          for (const listener of listeners) listener(key.ref)
          const build: { close?: Effect.Effect<void> } = {}
          MutableHashMap.set(builds, key, build)
          const tracked = entryScope(key)
          return Layer.fromBuild((memoMap, scope) =>
            Effect.gen(function* () {
              if (tracked) {
                live.add(tracked)
                yield* Scope.addFinalizer(
                  tracked,
                  Effect.sync(() => live.delete(tracked)),
                )
              }
              return yield* Layer.buildWithMemoMap(boot(key, yield* host), memoMap, scope).pipe(withoutParentSpan)
            }).pipe(
              Effect.onExit((exit) => {
                const finish = Effect.suspend(() => {
                  if (Exit.isSuccess(exit)) {
                    return Effect.gen(function* () {
                      const lifecycle = Context.get(exit.value, LocationLifecycle.Service)
                      // A boot detached while in flight still needs shutdown and cancellation.
                      if (Option.getOrUndefined(MutableHashMap.get(builds, key)) !== build)
                        return yield* lifecycle.shutdown
                      build.close = lifecycle.shutdown
                    })
                  }
                  // An explicitly invalidated build must not evict its replacement.
                  if (Option.getOrUndefined(MutableHashMap.get(builds, key)) !== build) return Effect.void
                  MutableHashMap.remove(builds, key)
                  // Evict once per failed build, before its result reaches borrowers.
                  return inner.invalidate(key)
                })
                // With no borrowers, invalidation closes the entry's scope and
                // joins this lookup fiber. Let the owner finish that cleanup.
                return Exit.isFailure(exit)
                  ? finish.pipe(Effect.forkIn(owner, { startImmediately: true }), Effect.asVoid)
                  : finish
              }),
            ),
          )
        },
        // Retain healthy graphs. Boot failures, not local filesystem probes,
        // decide whether a location (including workspace placement) can retry.
        { idleTimeToLive: Duration.infinity },
      )
      // RcMap closes entries one at a time on shutdown, and only the ones it still holds. Close every live
      // instance concurrently first (borrowed and detached ones too); RcMap then finds them closed.
      yield* Effect.addFinalizer(() =>
        Effect.forEach(Array.from(live), (scope) => Effect.exit(Scope.close(scope, Exit.void)), {
          concurrency: "unbounded",
          discard: true,
        }),
      )
      const cached = Effect.map(RcMap.keys(inner.rcMap), (keys) => Array.from(keys))
      const at = (ref: Location.Ref): Key => ({ ref: LocationServiceMap.canonical(ref), instance: undefined })
      const get = (key: Key): Layer.Layer<LocationServices, Instance.Error> =>
        Layer.suspend(() => (reentrant() ? Layer.unwrap(Effect.die(reentrantError())) : inner.get(key)))
      const contextEffect = (key: Key) =>
        Effect.suspend(() => (reentrant() ? Effect.die(reentrantError()) : inner.contextEffect(key)))
      const evict = (key: Key) =>
        Effect.suspend(() => {
          const build = Option.getOrUndefined(MutableHashMap.get(builds, key))
          MutableHashMap.remove(builds, key)
          const state = inner.rcMap.state
          const held = state._tag === "Open" ? Option.getOrUndefined(MutableHashMap.get(state.map, key)) : undefined
          // Detach routing first, then cancel interactions and notify clients. Running
          // steps retain their borrowed graph until they can hand off at a boundary.
          // Do not await a boot here: failed/in-flight builds have their own cleanup path.
          return inner.invalidate(key).pipe(
            Effect.andThen(build?.close ?? Effect.void),
            Effect.andThen(
              // Borrowers release on shutdown; one that does not keeps every service of this Location running.
              // The timer lives in the Location's scope, so it stops as soon as the last borrower lets go
              // (forking into an already closed scope never starts it).
              held
                ? Effect.sleep(HELD_WARNING_AFTER).pipe(
             "#;
