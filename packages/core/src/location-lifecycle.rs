//! Rust counterpart of the TypeScript module `romacode/packages/core/src/location-lifecycle.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Context, Deferred, Effect, Layer, Schema, Scope } from "effect"
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { LocationEvent } from "@romacode/schema/location-event"
//   import { Bus } from "./bus.js"
//   import { Form } from "./form.js"
//   import { Location } from "./location.js"
//   import { LocationServiceMap } from "./location-service-map.js"
//   import { Permission } from "./permission.js"
//   import { Project } from "./project.js"
//   import { Rpc } from "./rpc.js"
//   import { SessionEvent } from "./session/event.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const node_SOURCE: &str = r#"makeLocationNode({
  service: Service,
  layer,
  deps: [Bus.node, Location.node, Permission.node, Project.node, Form.node, Rpc.node],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const isSessionEvent = Schema.is(SessionEvent.Durable)
const durableSessionEventTypes: ReadonlySet<string> = new Set(
  SessionEvent.DurableDefinitions.map((definition) => definition.type),
)


>()("@romacode/LocationLifecycle") {}

const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const bus = yield* Bus.Service
    const location = yield* Location.Service
    const permission = yield* Permission.Service
    const forms = yield* Form.Service
    const rpc = yield* Rpc.Service
    const project = yield* Project.Service
    const scope = yield* Effect.scope
    const self = LocationServiceMap.canonical(
      Location.Ref.make({ directory: location.directory, workspaceID: location.workspaceID }),
    )
    yield* project.activate(location.project.id)
    const unsubscribe = yield* bus.listen((event) => {
      if (!event.location || !durableSessionEventTypes.has(event.type)) return Effect.void
      const ref = LocationServiceMap.canonical(event.location)
      if (ref.directory !== self.directory || ref.workspaceID !== self.workspaceID) return Effect.void
      if (!isSessionEvent(event)) return Effect.void
      // Listeners run inside publish; keep the write and its Project event off that path.
      return project.activate(location.project.id, { forkIn: scope })
    })
    yield* Effect.addFinalizer(() => unsubscribe)
    let closed = false
    let retained = 0
    const done = yield* Deferred.make<void>()
    const shutdown = Effect.suspend(() => {
      if (closed) return Deferred.await(done)
      closed = true
      return Effect.gen(function* () {
        yield* permission.close
        yield* forms.close
        yield* rpc.close
        yield* bus.publish(
          LocationEvent.Shutdown,
          {},
          {
            location: Location.Ref.make({ directory: location.directory, workspaceID: location.workspaceID }),
          },
        )
      }).pipe(Effect.ensuring(Deferred.succeed(done, undefined)))
    }).pipe(Effect.uninterruptible)
    return Service.of({
      isClosed: () => closed,
      shutdown,
      awaitShutdown: Deferred.await(done),
      retain: Effect.acquireRelease(
        Effect.sync(() => {
          retained++
        }),
        () =>
          Effect.sync(() => {
            retained--
          }),
      ),
      isRetained: () => retained > 0,
    })
  }),
)"#;
