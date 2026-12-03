//! Rust counterpart of the TypeScript module `romacode/packages/core/src/flag.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Context, Effect, Layer, PubSub, Record, Stream } from "effect"
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { ConfigFlag } from "@romacode/schema/config/flag"
//   import { Event, type Entry } from "@romacode/schema/config"
//   import { Bus } from "./bus.js"
//   import { App } from "./app.js"
//   import { Config } from "./config.js"
//   import { FlagResolve } from "./flag/resolve.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Key = String /* ConfigFlag.Key */; // original: type Key = ConfigFlag.Key
pub type State = String /* FlagResolve.State */; // original: type State = FlagResolve.State
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub current: String /* () => Record<Key, State> */,
    pub changes: String /* () => Stream.Stream<ReadonlySet<Key>> */,
    pub all: String /* Effect.Effect<Record<Key, State>> */,
    pub enabled: String /* (key: Key) => Effect.Effect<boolean> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const Overrides_SOURCE: &str = r#"FlagResolve.Overrides"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const resolve_SOURCE: &str = r#"FlagResolve.resolve"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const layer_SOURCE: &str = r#"Layer.effect(
  Service,
  Effect.gen(function* () {
    const bus = yield* Bus.Service
    return yield* make(bus.subscribe(Event.Updated))
  }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const testLayer_SOURCE: &str = r#"(
  entries: Entry[] = [],
  options?: { readonly app?: Partial<App.Info>"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"makeLocationNode({
  service: Service,
  layer,
  deps: [App.node, Config.node, Bus.node],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const all_SOURCE: &str = r#"Service.use((flags) => flags.all)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const enabled_SOURCE: &str = r#"(key: Key) => Service.use((flags) => flags.enabled(key))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const make = Effect.fnUntraced(function* (updates: Stream.Stream<unknown>) {
  const app = yield* App.Service
  const config = yield* Config.Service
  const overrides = yield* Overrides
  const changes = yield* PubSub.unbounded<ReadonlySet<Key>>()
  yield* Effect.addFinalizer(() => PubSub.shutdown(changes))
  const resolveEntries = (entries: readonly Entry[]) => resolve({ entries, channel: app.channel, overrides })
  let current = resolveEntries(yield* config.entries())
  const refresh = Effect.gen(function* () {
    const next = resolveEntries(yield* config.entries())
    const changed = new Set(
      Record.keys(ConfigFlag.registry).filter((key) => current[key].enabled !== next[key].enabled),
    )
    current = next
    if (changed.size > 0) yield* PubSub.publish(changes, changed)
  })
  yield* updates.pipe(
    Stream.runForEach(() => refresh),
    Effect.forkScoped({ startImmediately: true }),
  )
  // Close the gap between the initial read and subscribing.
  yield* refresh
  return Service.of({
    current: () => current,
    changes: () => Stream.fromPubSub(changes),
    all: Effect.map(config.entries(), resolveEntries),
    enabled: (key) => Effect.map(config.entries(), (entries) => resolveEntries(entries)[key].enabled),
  })
})

/** Static flag fixture. Use Flag.node with Config.testLayer to exercise config updates. */
 readonly overrides?: string },
) =>
  Layer.effect(Service, make(Stream.never)).pipe(
    Layer.provideMerge(
      Layer.mergeAll(App.layer(options?.app), Config.testLayer(entries), Layer.succeed(Overrides, options?.overrides)),
    ),
  )

/** Every flag with its value and where it came from. */"#;
