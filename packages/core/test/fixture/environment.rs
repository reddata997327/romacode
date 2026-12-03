//! Rust counterpart of the TypeScript module `romacode/packages/core/test/fixture/environment.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Environment } from "@romacode/core/environment/index"
//   import { CrossSpawnSpawner } from "@romacode/util/cross-spawn-spawner"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Effect, Layer } from "effect"
//   import { ChildProcess, ChildProcessSpawner } from "effect/process"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const hostEnvironmentLayer_SOURCE: &str = r#"Layer.effect(
  Environment.Service,
  Effect.gen(function* () {
    const spawner = yield* ChildProcessSpawner.ChildProcessSpawner
    return Environment.local(spawner)
  }),
).pipe(Layer.provide(LayerNode.compile(CrossSpawnSpawner.node)))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const recordingEnvironmentLayer_SOURCE: &str = r#"(spawns: Array<ChildProcess.Command>) =>
  Layer.effect(
    Environment.Service,
    Effect.gen(function* () {
      const environment = yield* Environment.Service
      return Environment.Service.of({
        ...environment,
        spawner: ChildProcessSpawner.make((command) => {
          spawns.push(command)
          return environment.spawner.spawn(command)
        }),
      })
    }),
  ).pipe(Layer.provide(hostEnvironmentLayer))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type EnvironmentFilesTransform = String /* (files: Environment.Files) => Partial<Environment.Files> */; // original: type EnvironmentFilesTransform = (files: Environment.Files) => Partial<Environment.Files>
pub fn transformEnvironmentFiles(_transform: String /* EnvironmentFilesTransform = () => ({}) */) {
    // return Layer.effect(
    //     Environment.Service,
    //     Effect.gen(function* () {
    //       const current = yield* Environment.Service
    //       return Environment.Service.of({
    //         ...current,
    //         files: { ...current.files, ...transform(current.files) },
    //       })
    //     }),
    //   ).pipe(Layer.provide(hostEnvironmentLayer))
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The host environment, without the workspace machinery: what a location with no `workspaceID`
 * resolves to.
 */
/**
 * The host environment with its spawner wrapped so a test can assert on every command that crosses
 * the seam. Spawning still really happens, so the process under test behaves normally.
 */
// Wrap real host filesystem operations without constructing workspace services."#;
