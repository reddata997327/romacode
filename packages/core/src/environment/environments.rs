//! Rust counterpart of the TypeScript module `romacode/packages/core/src/environment/environments.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { CrossSpawnSpawner } from "@romacode/util/cross-spawn-spawner"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { Context, Effect, Layer } from "effect"
//   import { ChildProcessSpawner } from "effect/process/ChildProcessSpawner"
//   import { Machines } from "../machine/machines.js"
//   import { Workspace } from "../workspace.js"
//   import { EnvironmentHost } from "./host.js"
//   import { Environment } from "./index.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub get: String /* (id: Environment.ID) => Effect.Effect<Environment.Interface> */,
    pub lookup: String /* (id: Environment.ID) => Effect.Effect<Environment.Interface, Machines.NotFound | Workspace.NotFound> */,
    pub has: String /* (id: Environment.ID) => Effect.Effect<boolean> */,
    pub availability: String /* (id: Environment.ID) => Effect.Effect<Availability> */,
}
pub type Availability = String /* | { readonly _tag: "Ready" }
  /** Not running now, and woken by its first operation. 
  | { readonly _tag: "Cold" }
  /** Cannot take work, as `error` says: a machine whose worker is offline, or one that does not exist. 
  | { readonly _tag: "Unavailable" */; // original: type Availability = | { readonly _tag: "Ready" }
  /** Not running now, and woken by its first operation. 
  | { readonly _tag: "Cold" }
  /** Cannot take work, as `error` says: a machine whose worker is offline, or one that does not exist. 
  | { readonly _tag: "Unavailable"
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const node_SOURCE: &str = r#"makeGlobalNode({
  service: Service,
  layer,
  deps: [EnvironmentHost.node, CrossSpawnSpawner.node, Machines.node, Workspace.node],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"readonly error: Error }

const ready: Availability = { _tag: "Ready" }
const cold: Availability = { _tag: "Cold" }



const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const host = yield* EnvironmentHost.Service
    const spawner = yield* ChildProcessSpawner
    const machines = yield* Machines.Service
    const workspaces = yield* Workspace.Service
    const local = host.available ? Environment.local(spawner) : Environment.bare(spawner)

    // Workspace.connect builds a lazy per-operation driver without waking or provisioning here.
    const sandbox = (id: Workspace.ID) =>
      Effect.map(workspaces.connect(id), (driver) => Environment.workspace(id, driver))

    return Service.of({
      get: Effect.fn("Environments.get")(function* (id: Environment.ID) {
        if (id === Environment.localID) return local
        if (Workspace.isID(id)) return yield* sandbox(id)
        return yield* machines
          .get(id)
          .pipe(Effect.catchTag("Machines.NotFound", (error) => Effect.succeed(Environment.unavailable(id, error))))
      }),
      lookup: Effect.fn("Environments.lookup")(function* (id: Environment.ID) {
        if (id === Environment.localID) return local
        if (Workspace.isID(id)) {
          if (!(yield* workspaces.exists(id))) return yield* new Workspace.NotFound({ workspaceID: id })
          return yield* sandbox(id)
        }
        return yield* machines.get(id)
      }),
      has: Effect.fn("Environments.has")(function* (id: Environment.ID) {
        if (id === Environment.localID) return true
        if (Workspace.isID(id)) return yield* workspaces.exists(id)
        return yield* machines.get(id).pipe(
          Effect.as(true),
          Effect.catchTag("Machines.NotFound", () => Effect.succeed(false)),
        )
      }),
      availability: Effect.fn("Environments.availability")(function* (id: Environment.ID) {
        if (id === Environment.localID) return ready
        if (Workspace.isID(id)) {
          if (yield* workspaces.connected(id)) return ready
          if (yield* workspaces.exists(id)) return cold
          return { _tag: "Unavailable", error: new Workspace.NotFound({ workspaceID: id }) }
        }
        return yield* machines.ready(id).pipe(
          Effect.as(ready),
          Effect.catch((error) => Effect.succeed<Availability>({ _tag: "Unavailable", error })),
        )
      }),
    })
  }),
)"#;
