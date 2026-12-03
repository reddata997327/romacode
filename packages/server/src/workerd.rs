//! Rust counterpart of the TypeScript module `romacode/packages/server/src/workerd.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Context, Effect } from "effect"
//   import type { Layer } from "effect"
//   import { BlobStore } from "@romacode/core/blob-store"
//   import { ConfigPluginSource } from "@romacode/core/config/plugin/source"
//   import { Database } from "@romacode/core/database/database"
//   import { sqliteLayer } from "@romacode/core/database/sqlite.workerd"
//   import type { DurableObjectStorage } from "@romacode/core/database/sqlite.workerd"
//   import { EnvironmentHost } from "@romacode/core/environment/host"
//   import { WorkspaceConnector } from "@romacode/core/environment/workspace-connector"
//   import { Image } from "@romacode/core/image"
//   import { Identity } from "@romacode/core/machine/identity"
//   import { VideoGeneration } from "@romacode/core/video-generation"
//   import { Workspace } from "@romacode/core/workspace"
//   import { CrossSpawnSpawner } from "@romacode/util/cross-spawn-spawner"
//   import type { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Npm } from "@romacode/util/npm"
//   import { ServerFetch } from "./fetch"
//   import { MachinesFlag } from "./handlers/machine"
//   import type { ServerOptions } from "./options"
//   import { withoutParentSpan } from "./request-tracing"
//   import { createRoutes } from "./routes"
//   import { WorkerdMachineLink } from "./workerd-machine-link"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ImageLimits = String /* Image.Limits */; // original: type ImageLimits = Image.Limits
pub type ImageResizerInput = String /* Image.ResizerInput */; // original: type ImageResizerInput = Image.ResizerInput
pub type ImageResizerOutput = String /* Image.ResizerOutput */; // original: type ImageResizerOutput = Image.ResizerOutput
pub type ImageResizer = String /* Image.Resizer */; // original: type ImageResizer = Image.Resizer
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Options {
    pub storage: DurableObjectStorage,
    pub state: Option<String /* WorkerdMachineLink.State */>,
    pub app: Option<String /* ServerOptions["app"] */>,
    pub password: Option<String>,
    pub cors: Option<String /* ServerOptions["cors"] */>,
    pub config: Option<String /* { readonly content?: string } */>,
    pub models: Option<String /* ServerOptions["models"] */>,
    pub fetch: Option<String /* ServerOptions["fetch"] */>,
    pub image: Option<ImageResizer>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Handler {
    pub alarm: String /* () => Promise<void> */,
}
pub const create_SOURCE: &str = r#"Effect.fn("ServerWorkerd.create")(function* (options: Options) {
  // Eviction can kill the isolate between a turn's Started and terminal events with no
  // teardown. The write-ahead execution claim plus the boot-time resume in `serve`
  // recovers such orphaned turns by replaying the drain from durable history on the next wake.
  return yield* serve(yield* ServerFetch.build(routes(options)), options)
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn routes(_options: Options, _overrides: Vec<String /* LayerNode.Replacements = */>) {
    // return createRoutes(serverOptions(options), () => [], [...replacements(options), ...overrides])
}
pub const serve_SOURCE: &str = r#"Effect.fn("ServerWorkerd.serve")(function* (
  context: Context.Context<Layer.Success<ReturnType<typeof routes>>>,
  options: Pick<Options, "cors" | "state">,
) {
  // The links first: a Session that resumes below may reach a machine, which must be online already.
  const link = yield* WorkerdMachineLink.make(options).pipe(Effect.provide(context))
  const handler = yield* ServerFetch.serve(context, ServerFetch.middleware(options))
  const run = Effect.runPromiseWith(yield* withoutParentSpan(Effect.context()))
  const workspace = Context.get(context, Workspace.Service)
  const served: Handler = Object.assign(
    (request: Request) => {
      const upgrade = link(request)
      return upgrade ? run(upgrade) : handler(request)
    },
    {
      alarm: () => run(Effect.asVoid(workspace.suspendIdle())),
      webSocketMessage: link.webSocketMessage,
      webSocketClose: link.webSocketClose,
      webSocketError: link.webSocketError,
    },
  )
  return served
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns ServerOptions).
pub fn serverOptions(_options: Options) {
    // return {
    //     app: options.app,
    //     password: options.password,
    //     cors: options.cors,
    //     fs: { filewatcher: false },
    //     // Durable event history is how a turn orphaned by eviction is recovered:
    //     // the boot-time resume replays it. A runtime that dies without teardown
    //     // cannot opt out of it, so this is not exposed as an option.
    //     events: { persist: true },
    //     config: { content: options.config?.content },
    //     models: { ...options.models, fetch: options.models?.fetch ?? false },
    //     fetch: options.fetch,
    //   }
}
// Original TypeScript signature (returns LayerNode.Replacements).
pub fn replacements(_options: Options) {
    // return [
    //     Database.node.replace(Database.configuredClient(sqliteLayer({ storage: options.storage }))),
    //     Identity.node.replace(Identity.kvNode),
    //     // Evaluate `experimental.machines` directly from inline config + overrides so waking a DO with hibernated
    //     // sockets never boots the config Location or arms `LocationActivity`'s idle-sweep timer.
    //     MachinesFlag.node.replace(MachinesFlag.inline(options.config?.content)),
    //     Workspace.node.replace(
    //       Workspace.configured({
    //         keepWarm: 0,
    //         pollInterval: null,
    //         onIdleScheduled: (atMs) => Effect.tryPromise(() => options.storage.setAlarm(atMs)),
    //         onIdleCleared: () =>
    //           options.storage.deleteAlarm ? Effect.tryPromise(() => options.storage.deleteAlarm!()) : Effect.void,
    //       }),
    //     ),
    //     // Kept here so ServerWorkerd.replacements stays self-contained when composed outside routes.ts.
    //     WorkspaceConnector.node.replace(Workspace.connectorNode),
    //     EnvironmentHost.node.replace(EnvironmentHost.unavailableLayer),
    //     CrossSpawnSpawner.node.replace(EnvironmentHost.unavailableSpawnerLayer),
    //     Npm.node.replace(Npm.unsupportedLayer),
    //     // Blobs need a local `blobs/` folder, which a Durable Object doesn't have.
    //     BlobStore.node.replace(BlobStore.unsupportedLayer),
    //     VideoGeneration.node.replace(VideoGeneration.unsupportedLayer),
    //     // Precompiled (internal and SDK) plugins only: no plugin-directory scan, npm
    //     // install, or import of plugin code from disk.
    //     ConfigPluginSource.node.replace(ConfigPluginSource.empty),
    //     ...(options.image === undefined ? [] : [Image.node.replace(Image.configured(options.image))]),
    //   ]
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The workerd runtime profile: boots romacode core and server inside a
 * Cloudflare Durable Object, with every intentionally-local service replaced
 * or disabled.
 *
 * - Database runs on the injected `DurableObjectStorage` SQLite.
 * - `Workspace` is configured with `keepWarm: 0`, `pollInterval: null`, and
 *   `storage.setAlarm` scheduling so the Durable Object can hibernate at zero
 *   idle cost. Callers forward the Durable Object's `alarm()` method to
 *   `handler.alarm()` (or `romacode.alarm()` via `@romacode/sdk/workerd`).
 * - Watcher is disabled through its option flag; pty, fff, and photon native
 *   modules resolve to inert stubs under the `workerd` bundle condition (pass
 *   `options.image` to supply a host image resizer).
 * - Bare locations use a typed no-execution-plane process spawner; FileSystem,
 *   FileSystemSearch, Snapshot, Vcs, Worktree, and Pty route or gate through
 *   Environment and EnvironmentHost (working on attached remote workspaces
 *   where supported and degrading or failing cleanly on bare locations). Npm
 *   fails package installs with a typed unsupported error.
 * - Blob storage and video generation report themselves unsupported: blobs are files on a local disk.
 * - Config is injected as a string (no filesystem); plugin discovery is
 *   precompiled-only, and stdio MCP reports the same no-plane failure as Shell.
 * - With the `machines` flag on, workers dial in to `machine.link` as on Node,
 *   upgraded through a `WebSocketPair` (see `WorkerdMachineLink`). Given the
 *   Durable Object's `state`, links use WebSocket Hibernation: an idle link
 *   leaves the object free to hibernate, and a wake carries it on unchanged.
 *
 * Bundle with the `workerd` condition, e.g.
 * `bun build src/workerd.ts --conditions=workerd --target=node`
 * (see `script/workerd-probe.ts`).
 */


esumes suspended Sessions, which may reach those machines, and answers machine-link upgrades through a
 * `WebSocketPair` and every other request through the routes behind the `RequestSite` and CORS middleware.
 */


/** The workerd replacement graph, applied after the standard server replacements. */"#;
