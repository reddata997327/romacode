//! Rust counterpart of the TypeScript module `romacode/packages/core/src/filesystem/file-watch.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { FileSystem } from "@romacode/schema/filesystem"
//   import type { Location } from "@romacode/schema/location"
//   import {
//   import { Bus } from "../bus.js"
//   import { Watcher } from "./watcher.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const TTL_SOURCE: &str = r#"Duration.hours(24)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const SWEEP_INTERVAL_SOURCE: &str = r#"Duration.minutes(5)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MAX_PER_LOCATION: i64 = 256;
#[derive(Debug, Clone, Default)]
pub struct DisabledError {
}

impl DisabledError {
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Input {
    pub location: String /* Location.Ref */,
    pub file: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub watch: String /* (input: Input) => Effect.Effect<void, DisabledError> */,
    pub unwatch: String /* (input: Input) => Effect.Effect<void> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const Options_SOURCE: &str = r#"Schema.Struct({
  enabled: Schema.optional(Schema.Boolean),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Options = String /* typeof Options.Type */; // original: type Options = typeof Options.Type
pub const layer_SOURCE: &str = r#"(options?: Options) =>
  Layer.effect(
    Service,
    Effect.gen(function* () {
      if (options?.enabled === false) {
        return Service.of({ watch: () => Effect.fail(new DisabledError()), unwatch: () => Effect.void })
      }
      const watcher = yield* Watcher.Service
      const bus = yield* Bus.Service
      const fs = yield* FSUtil.Service
      const scope = yield* Effect.scope
      const lock = yield* Semaphore.make(1)
      const locations = new Map<string, Map<string, Entry>>()
      const locationKey = (location: Location.Ref) => JSON.stringify([location.directory, location.workspaceID])

      const remove = (key: string, file: string) => {
        const files = locations.get(key)
        const entry = files?.get(file)
        if (!files || !entry) return
        files.delete(file)
        if (files.size === 0) locations.delete(key)
        return entry
      }

      const stop = (key: string, file: string) =>
        Effect.suspend(() => {
          const entry = remove(key, file)
          if (!entry) return Effect.void
          return Scope.close(entry.scope, Exit.void)
        })

      const start = Effect.fnUntraced(function* (key: string, input: Input) {
        const child = yield* Scope.fork(scope)
        yield* Effect.gen(function* () {
          const updates = yield* watcher.subscribe({ path: input.file, type: "file" })
          yield* Stream.runForEach(updates, () =>
            Effect.gen(function* () {
              const exists = yield ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn configured(_options: Options) {
    // return makeGlobalNode({ service: Service, layer: layer(options), deps: [Watcher.node, Bus.node, FSUtil.node] })
}
pub const node_SOURCE: &str = r#"configured()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#") {
  override get message() {
    return "File watching is disabled"
  }
}





type Entry = { expires: number; scope: Scope.Closeable }

// Global rather than location-scoped so watches outlive idle location eviction."#;
