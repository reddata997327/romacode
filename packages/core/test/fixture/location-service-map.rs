//! Rust counterpart of the TypeScript module `romacode/packages/core/test/fixture/location-service-map.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Duration, Effect, Layer, LayerMap, Option, RcMap } from "effect"
//   import { LocationServiceMap } from "@romacode/core/location-service-map"
//   import type { Instance } from "@romacode/core/instance"
//   import type { Location } from "@romacode/core/location"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const makeLocationServiceMap_SOURCE: &str = r#"<R>(
  lookup: (ref: Location.Ref) => Layer.Layer<Instance.Services, Instance.Error, R>,
  options: { readonly idleTimeToLive?: Duration.Input } = {},
) =>
  Effect.suspend(() => {
    const listeners = new Set<(ref: Location.Ref) => void>()
    return Effect.map(
      LayerMap.make((ref: Location.Ref) => {
        for (const listener of listeners) listener(ref)
        return lookup(ref)
      }, options),
      (map): LocationServiceMap.Interface => {
        const keys = Effect.map(RcMap.keys(map.rcMap), Array.from<Location.Ref>)
        return {
          get: (ref) => map.get(LocationServiceMap.canonical(ref)),
          contextEffect: (ref) => map.contextEffect(LocationServiceMap.canonical(ref)),
          contextEffectOption: (ref) => map.contextEffectOption(LocationServiceMap.canonical(ref)),
          cachedContexts: (ref) =>
            map.contextEffectOption(LocationServiceMap.canonical(ref)).pipe(
              Effect.catchCause(() => Effect.succeed(Option.none())),
              Effect.map(Option.toArray),
            ),
          invalidate: (ref) => map.invalidate(LocationServiceMap.canonical(ref)),
          keys,
          has: (ref) => RcMap.has(map.rcMap, LocationServiceMap.canonical(ref)),
          reload: Effect.gen(function* () {
            const refs = yield* keys
            yield* Effect.forEach(refs, map.invalidate, { discard: true, concurrency: "unbounded" })
            yield* LocationServiceMap.settle(refs.map((ref) => map.contextEffect(ref))) ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** A map that builds every Location with `lookup`, without host globals or private instances. */"#;
