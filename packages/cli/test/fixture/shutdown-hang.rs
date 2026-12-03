//! Rust counterpart of the TypeScript module `romacode/packages/cli/test/fixture/shutdown-hang.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { NodeRuntime } from "@effect/platform-node"
//   import { CrossSpawnSpawner } from "@romacode/util/cross-spawn-spawner"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Context, Effect, Layer } from "effect"
//   import { ChildProcess } from "effect/process"
//   import { ShutdownDeadline } from "../../src/shutdown-deadline"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"class Hung extends Context.Service<Hung, {}>()("test/Hung") {}

// Owns a running child, then a finalizer that never finishes, so releasing the layer hangs before the child stops.
const hung = LayerNode.make({
  service: Hung,
  layer: Layer.effect(
    Hung,
    Effect.gen(function* () {
      const child = yield* ChildProcess.make(process.execPath, ["-e", "setInterval(() => {}, 1000)"])
      yield* Effect.addFinalizer(() => Effect.never)
      console.log(`SHUTDOWN_READY ${child.pid}`)
      return Hung.of({})
    }),
  ),
  deps: [CrossSpawnSpawner.node],
})

Effect.gen(function* () {
  yield* ShutdownDeadline.install(Number(process.argv[2]))
  yield* Layer.build(LayerNode.compile(hung))
  return yield* Effect.never
}).pipe(Effect.scoped, NodeRuntime.runMain)"#;
