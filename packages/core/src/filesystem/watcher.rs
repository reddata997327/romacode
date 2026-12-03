//! Rust counterpart of the TypeScript module `romacode/packages/core/src/filesystem/watcher.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createWrapper } from "@parcel/watcher/wrapper.js"
//   import type ParcelWatcher from "@parcel/watcher"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { isRecord } from "@romacode/util/record"
//   import { Cause, Context, Effect, FiberSet, Layer, PubSub, RcMap, Stream } from "effect"
//   import { lazy } from "../util/lazy.js"
//   import { watch } from "node:fs"
//   import path from "path"
//   import loadBinding from "./watcher-binding.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const hasNativeBinding_SOURCE: &str = r#"() => !!watcher()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Update = String /* ParcelWatcher.Event */; // original: type Update = ParcelWatcher.Event
pub type WatchInput = String /* | { readonly path: string */; // original: type WatchInput = | { readonly path: string
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NativeInterface {
    pub subscribe: String /* ( */,
    pub input: String /* Target & { readonly publish: (update: Update) => void }, */,
}
#[derive(Debug, Clone, Default)]
pub struct Native {
}

impl Native {
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub subscribe: String /* (input: WatchInput, onReady?: Effect.Effect<void>) => Effect.Effect<Stream.Stream<Update>> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Options {
    pub enabled: Option<bool>,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
#[derive(Debug, Clone, Default)]
pub struct Test {
}

impl Test {
}
pub const layer_SOURCE: &str = r#"(options?: Options) =>
  Layer.effect(
    Service,
    Effect.gen(function* () {
      if (options?.enabled === false) {
        return Service.of({ subscribe: () => Effect.succeed(Stream.empty) })
      }
      const native = yield* Native

      // Keys compare structurally (effect Equal), so equivalent watches share one entry.
      const watchers = yield* RcMap.make({
        lookup: (key: Target) =>
          Effect.gen(function* () {
            const pubsub = yield* Effect.acquireRelease(PubSub.unbounded<Update>(), (pubsub) => PubSub.shutdown(pubsub))
            const subscription = yield* Effect.acquireRelease(
              native.subscribe({
                ...key,
                publish: (update) => PubSub.publishUnsafe(pubsub, update),
              }),
              (subscription) =>
                subscription
                  ? Effect.promise(() => subscription.unsubscribe()).pipe(
                      Effect.ignoreCause,
                      Effect.andThen(Effect.logInfo("watcher stopped", { path: key.target, type: key.type })),
                    )
                  : Effect.void,
              // Native subscription may stay pending up to SUBSCRIBE_TIMEOUT_MS"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const testLayer_SOURCE: &str = r#"Layer.effectContext(
  Effect.gen(function* () {
    const subscriptions: WatchInput[] = []
    const active = new Map<(update: Update) => void, (path: string) => boolean>()
    const native = Native.of({
      subscribe: (input) =>
        Effect.sync(() => {
          subscriptions.push(
            input.type === "file"
              ? { path: input.target, type: "file" }
              : input.type === "entries"
                ? { path: input.target, type: "entries", names: input.names }
                : input.ignore.length > 0
                  ? { path: input.target, type: "directory", ignore: input.ignore }
                  : { path: input.target, type: "directory" },
          )
          // Ignore entries resolve against the target like the parcel wrapper's
          // literal paths. Glob entries resolve to paths nothing lives under, so
          // they are inert here rather than compiled the way parcel compiles them.
          const ignored = input.ignore.map((entry) => path.resolve(input.target, entry))
          active.set(input.publish, (target) => {
            if (input.type === "file") return target === input.target
            if (input.type === "entries")
              return path.dirname(target) === input.target && input.names.includes(path.basename(target))
            return FSUtil.contains(input.target, target) && !ignored.some((entry) => FSUtil.contains(entry, target))
          })
          return {
            unsubscribe: () => {
              ac ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const nativeLayer_SOURCE: &str = r#"Layer.effect(
  Native,
  Effect.gen(function* () {
    // Native callbacks log through the layer's context, and their fibers end with it.
    const runFork = yield* FiberSet.makeRuntime()
    return Native.of({
      subscribe: (input) => {
        if (input.type === "file" || input.type === "entries") {
          const directory = input.type === "file" ? path.dirname(input.target) : input.target
          const names = new Set(input.type === "file" ? [path.basename(input.target)] : input.names)
          return Effect.try({
            try: () =>
              watch(directory, { recursive: false }, (_event, file) => {
                if (file && !names.has(file)) return
                for (const name of file ? [file] : names) {
                  input.publish({ path: path.join(directory, name), type: "update" })
                }
              }),
            catch: (error) => error,
          }).pipe(
            Effect.map((subscription): Subscription => {
              subscription.on("error", (error: unknown) =>
                runFork(Effect.logError("watcher callback failed", { path: directory, error })),
              )
              return { unsubscribe: () => Promise.resolve(subscription.close()), backend: "node" }
            }),
            // A missing directory (ENOENT) ends subscriber streams instead of crashing the watch.
            Effect.catch((error) =>
              isRecord(error) && error.code === "ENOENT"
                ? Effect.undefined
           ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn configured(_options: Options) {
    // return makeGlobalNode({ service: Service, layer: layer(options), deps: [nativeNode] })
}
pub const node_SOURCE: &str = r#"configured()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// @ts-ignore










const SUBSCRIBE_TIMEOUT_MS = 10_000

const watcher = lazy((): typeof ParcelWatcher | undefined => {
  try {
    return createWrapper(loadBinding()) as typeof ParcelWatcher
  } catch {
    return
  }
})

function getBackend() {
  if (process.platform === "win32") return "windows"
  if (process.platform === "darwin") return "fs-events"
  if (process.platform === "linux") return "inotify"
}

 readonly type: "file" }
  | { readonly path: string; readonly type: "entries"; readonly names: readonly string[] }
  | { readonly path: string; readonly type: "directory"; readonly ignore?: readonly string[] }

type Subscription = {
  readonly unsubscribe: () => Promise<void>
  /** Backend name for logging, e.g. "node" or "fs-events". */
  readonly backend?: string
}

type Target = {
  readonly target: string
  readonly ignore: readonly string[]
} & (
  | { readonly type: "entries"; readonly names: readonly string[] }
  | { readonly type: "file" | "directory"; readonly names?: readonly string[] }
)



/** Uses fs.watch for immediate entries and Parcel for recursive directories. */








interface TestInterface extends Interface {
  /** Delivers one update to every active watch whose target covers `update.path`. */
  readonly emit: (update: Update) => Effect.Effect<void>
  /** Returns every subscribe call observed so far, in order. */
  readonly subscriptions: () => Effect.Effect<readonly WatchInput[]>
}




              // scope shutdown must not wait behind an uninterruptible acquisition.
              { interruptible: true },
            )
            if (!subscription) {
              // Unsupported backend: end subscriber streams instead of hanging them.
              yield* PubSub.shutdown(pubsub)
              return pubsub
            }
            yield* Effect.logInfo("watcher started", {
              path: key.target,
              type: key.type,
              backend: subscription.backend,
              ignores: key.ignore.length,
            })
            return pubsub
          }),
      })

      const subscribe = Effect.fnUntraced(function* (input: WatchInput, onReady: Effect.Effect<void> = Effect.void) {
        const target = path.resolve(input.path)
        const ignore = [...new Set(input.type === "directory" ? (input.ignore ?? []) : [])].toSorted()
        const names = [...new Set(input.type === "entries" ? input.names : [])].toSorted()
        yield* Effect.logInfo("watcher subscribe", {
          path: target,
          type: input.type,
          ignores: ignore.length,
        })
        return Stream.unwrap(
          Effect.gen(function* () {
            const pubsub = yield* RcMap.get(watchers, { type: input.type, target, ignore, names })
            const subscription = yield* PubSub.subscribe(pubsub)
            if (yield* PubSub.isShutdown(pubsub)) return Stream.empty
            yield* onReady
            return Stream.fromSubscription(subscription)
          }),
        )
      })

      return Service.of({ subscribe })
    }),
  )

/** Real subscription lifecycle with in-memory, path-filtered event delivery. */
const nativeNode = makeGlobalNode({ service: Native, layer: nativeLayer, deps: [] })



function subscribeDirectory(
  native: typeof ParcelWatcher | undefined,
  backend: ParcelWatcher.BackendType | undefined,
  directory: string,
  ignore: readonly string[],
  publish: (update: Update) => void,
  runFork: (effect: Effect.Effect<void>) => unknown,
): Effect.Effect<Subscription | undefined> {
  if (!native || !backend) {
    return Effect.logError("watcher backend not supported", { directory, platform: process.platform }).pipe(
      Effect.as(undefined),
    )
  }
  const callback: ParcelWatcher.SubscribeCallback = (error, updates) => {
    if (error) runFork(Effect.logError("watcher callback failed", { error }))
    for (const update of updates) publish(update)
  }
  // Copy `ignore`: it aliases the RcMap key, whose structural hash is cached,
  // so the array handed to native code must never be the mutable original.
  const pending = native.subscribe(directory, callback, { ignore: [...ignore], backend })
  return Effect.promise(() => pending).pipe(
    Effect.map((subscription) => ({ unsubscribe: () => subscription.unsubscribe(), backend })),
    // Interruption (including the timeout below) abandons the pending native
    // subscription, so close it once it eventually resolves.
    Effect.onInterrupt(() =>
      Effect.sync(() => {
        pending.then((subscription) => subscription.unsubscribe()).catch(() => {})
      }),
    ),
    Effect.timeout(SUBSCRIBE_TIMEOUT_MS),
    Effect.catchCause((cause) =>
      Effect.logError("failed to subscribe", {
        directory,
        cause: Cause.pretty(cause),
      }).pipe(Effect.as(undefined)),
    ),
  )
}"#;
