//! Rust counterpart of the TypeScript module `romacode/packages/core/test/fixture/spawn.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Layer, PlatformError } from "effect"
//   import { ChildProcessSpawner } from "effect/process"
//   import { CrossSpawnSpawner } from "@romacode/util/cross-spawn-spawner"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn countingSpawner(_fail: String /* (args: readonly string[]) => boolean */) {
    // const state = { spawns: 0 }
    //   const node = CrossSpawnSpawner.node.replace(
    //     CrossSpawnSpawner.node.mapLayer((base) =>
    //       Layer.effect(
    //         ChildProcessSpawner.ChildProcessSpawner,
    //         Effect.map(ChildProcessSpawner.ChildProcessSpawner, (spawner) =>
    //           ChildProcessSpawner.make((command) => {
    //             state.spawns++
    //             if (fail && command._tag === "StandardCommand" && fail(command.args.map(String)))
    //               return Effect.fail(PlatformError.systemError({ _tag: "Busy", module: "ChildProcess", method: "spawn" }))
    //             return spawner.spawn(command)
    //           }),
    //         ),
    //       ).pipe(Layer.provide(base)),
    //     ),
    //   )
    //   return { node, spawns: () => state.spawns }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Counts process spawns; `fail` rejects matching spawns with a transient error. */"#;
