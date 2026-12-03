//! Rust counterpart of the TypeScript module `romacode/packages/core/src/location-service-map.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Context, Effect, Exit, Layer, Option, Scope } from "effect"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Node } from "@romacode/util/effect/app-node"
//   import { AbsolutePath } from "@romacode/schema/schema"
//   import path from "path"
//   import { Location } from "./location.js"
//   import type { Instance } from "./instance.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub get: String /* (ref: Location.Ref) => Layer.Layer<Instance.Services, Instance.Error> */,
    pub contextEffect: String /* ( */,
    pub ref: String /* Location.Ref, */,
    pub contextEffectOption: String /* ( */,
    pub cachedContexts: String /* ( */,
    pub invalidate: String /* (ref: Location.Ref) => Effect.Effect<void> */,
    pub reload: String /* Effect.Effect<void, Instance.Error> */,
    pub keys: String /* Effect.Effect<readonly Location.Ref[]> */,
    pub has: String /* (ref: Location.Ref) => Effect.Effect<boolean> */,
    pub instances: Option<String /* (build: PrivateBuild) => Effect.Effect<PrivateInstances> */>,
    pub onBoot: Option<String /* (listener: (ref: Location.Ref) => void) => () => void */>,
}
pub type PrivateBuild = String /* (
  ref: Location.Ref,
  key: string,
  host: LayerNode.Host,
) => Layer.Layer<Instance.Services, Instance.Error> */; // original: type PrivateBuild = (
  ref: Location.Ref,
  key: string,
  host: LayerNode.Host,
) => Layer.Layer<Instance.Services, Instance.Error>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PrivateInstances {
    pub get: String /* (ref: Location.Ref, key: string) => Layer.Layer<Instance.Services, Instance.Error> */,
    pub has: String /* (ref: Location.Ref, key: string) => Effect.Effect<boolean> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
    pub fn get(_ref: String /* Location.Ref */) {
        // static get(ref: Location.Ref) {
        //     return Layer.unwrap(Effect.map(Service, (locations) => locations.get(ref)))
    }
}
pub const node_SOURCE: &str = r#"LayerNode.unbound(Service, Node.tags.values.global)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const settle_SOURCE: &str = r#"Effect.fnUntraced(function* <E>(builds: readonly Effect.Effect<unknown, E, Scope.Scope>[]) {
  const results = yield* Effect.forEach(builds, (build) => Effect.scoped(build).pipe(Effect.asVoid, Effect.exit), {
    concurrency: "unbounded",
  })
  const failure = results.find(Exit.isFailure)
  if (failure) return yield* Effect.failCause(failure.cause)
  yield* Effect.logInfo("location services reloaded", { count: builds.length })
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn canonical(_ref: String /* Location.Ref */) {
    // // Workspace refs can hold remote POSIX paths even on a Windows host.
    //   const flavor = process.platform === "win32" && !ref.directory.startsWith("/") ? path.win32 : path.posix
    //   const normalized = flavor.normalize(ref.directory)
    //   const trailing = normalized.endsWith(flavor.sep) && normalized.length > flavor.parse(normalized).root.length
    //   return Location.Ref.make({
    //     directory: AbsolutePath.make(trailing ? normalized.slice(0, -1) : normalized),
    //     workspaceID: ref.workspaceID,
    //   })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Builds the private instance for `key` at `ref` on a cache miss, standing on the host's Stage-1 globals. */




/** Boots every replacement now and fails with the first failure only after all builds settle. */
/** Normalize equivalent placements before they become resource-cache keys. */"#;
