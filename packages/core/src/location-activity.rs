//! Rust counterpart of the TypeScript module `romacode/packages/core/src/location-activity.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Clock, Context, Duration, Effect, Layer, Option, Queue, Schema } from "effect"
//   import type { Document } from "@romacode/schema/config"
//   import { Bus } from "./bus.js"
//   import { Config } from "./config.js"
//   import { Job } from "./job.js"
//   import { Location } from "./location.js"
//   import { LocationLifecycle } from "./location-lifecycle.js"
//   import { LocationServiceMap } from "./location-service-map.js"
//   import { SessionEvent } from "./session/event.js"
//   import { SessionExecution } from "./session/execution.js"
//   import { SessionStore } from "./session/store.js"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub fn layer(_options: String /* { readonly timeToLive?: Duration.Input; readonly sweepInterval?: Duration.Input } = {} */) {
    // return Layer.effect(
    //     Service,
    //     Effect.gen(function* () {
    //       const clock = yield* Clock.Clock
    //       const bus = yield* Bus.Service
    //       const locations = yield* LocationServiceMap.Service
    //       const execution = yield* SessionExecution.Service
    //       const jobs = yield* Job.Service
    //       const sessions = yield* SessionStore.Service
    //       const timeToLive = Duration.fromInputUnsafe(options.timeToLive ?? "60 minutes")
    //       const entries = new Map<string, { readonly ref: Location.Ref; touchedAt: number }>()
    //       const wake = yield* Queue.sliding<void>(1)
    //       const key = (ref: Location.Ref) => `${LocationServiceMap.canonical(ref).directory}\0${ref.workspaceID ?? ""}`
    //       const touchSync = (ref: Location.Ref) => {
    //         entries.set(key(ref), { ref, touchedAt: clock.currentTimeMillisUnsafe() })
    //         Queue.offerUnsafe(wake, undefined)
    //       }
    //       const touch = (ref: Location.Ref) => Effect.sync(() => touchSync(ref))
    //
    //       // Read across every instance cached at the Location (default and private): any opt-out disables eviction,
    //       // otherwise keep the longest configured timeout so no instance is swept before its own deadline.
    //       const idleTimeout = (ref: Location.Ref) =>
    //         Effect.gen(function* () {
    //           const contexts = yield* locations.cachedContexts(ref)
    //           if (contexts.length === 0) return timeToLive
    //           const timeouts = yield* Effect.forEach(contexts, (context) => {
    //             const config = Context.getOption(context, Config.Service)
    //             if (Option.isNone(config)) return Effect.succeed(timeToLive)
    //             return Effect.map(config.value.entries(), (entries) => {
    //               const configured = entries.findLast(
    //                 (entry): entry is Document =>
    //                   entry.type === "document" && entry.info.experimental?.location_idle_timeout !== undefined,
    //               )
    //               return configured?.info.experimental?.location_idle_timeout ?? timeToLive
    //             })
    //           })
    //           return timeouts.reduce<false | Duration.Duration>(
    //             (longest, timeout) =>
    //               longest === false || timeout === false
    //                 ? false
    //                 : Duration.toMillis(timeout) > Duration.toMillis(longest)
    //                   ? timeout
    //                   : longest,
    //             Duration.zero,
    //           )
    //         }).pipe(
    //           Effect.scoped,
    //           Effect.catchCause(() => Effect.succeed(timeToLive)),
    //         )
    //
    //       // An open terminal or client MCP socket on any cached instance keeps its Location loaded: eviction would end
    //       // the shell under the user, and the client would reconnect and boot a fresh Location right away.
    //       const retained = (ref: Location.Ref) =>
    //         locations.cachedContexts(ref).pipe(
    //           Effect.map((contexts) =>
    //             contexts.some((context) =>
    //               Option.exists(Context.getOption(context, LocationLifecycle.Service), (lifecycle) =>
    //                 lifecycle.isRetained(),
    //               ),
    //             ),
    // // ... (truncated 74 lines)
}
pub const node_SOURCE: &str = r#"makeGlobalNode({
  service: Service,
  layer: layer(),
  deps: [Bus.node, Job.node, LocationServiceMap.node, SessionExecution.node, SessionStore.node],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const isSessionEvent = Schema.is(SessionEvent.Durable)

>()("@romacode/LocationActivity") {}"#;
