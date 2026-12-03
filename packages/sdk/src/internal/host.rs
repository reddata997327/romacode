//! Rust counterpart of the TypeScript module `romacode/packages/sdk/src/internal/host.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Automation } from "@romacode/core/automation"
//   import { Instance } from "@romacode/core/instance/service"
//   import { SdkPlugins } from "@romacode/core/plugin/sdk"
//   import type { Plugin } from "@romacode/plugin/effect/plugin"
//   import { Session } from "@romacode/core/session"
//   import { Workspace } from "@romacode/core/workspace"
//   import { WorkspaceDriver } from "@romacode/core/workspace/driver"
//   import { ServerFetch } from "@romacode/server/fetch"
//   import { createEmbeddedRoutes } from "@romacode/server/routes"
//   import type { AppOptions, ServerOptions } from "@romacode/server/options"
//   import type { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Context, Effect, Layer, ManagedRuntime, Scope } from "effect"
//   import { Base64 } from "effect/encoding"
//   import { layer, type LogOptions } from "../logging"
//   import { OwnedFetch } from "./fetch"
//   import { SdkInstances } from "./instances"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CreateOptions {
    pub log: Option<LogOptions>,
    pub plugins: Option<String /* ReadonlyArray<Plugin> */>,
    pub workspaceProviders: Option<String /* Readonly<Record<string, WorkspaceDriver.Interface>> */>,
}
pub type RequestHandler = String /* (request: Request) => Promise<Response> */; // original: type RequestHandler = (request: Request) => Promise<Response>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EmbedOptions {
    pub overrides: Option<String /* LayerNode.Replacements */>,
    pub profile: Option<String /* Profile<H> */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Profile {
    pub routes: String /* (overrides: LayerNode.Replacements) => Routes */,
    pub serve: String /* (context: Context.Context<Layer.Success<Routes>>) => Effect.Effect<H, never, Scope.Scope> */,
    pub password: Option<String>,
}
pub const create_SOURCE: &str = r#"Effect.fn("EmbeddedHost.create")(function* <R = never, H extends RequestHandler = RequestHandler>(
  options: CreateOptions<R> = {},
  embed: EmbedOptions<H> = {},
) {
  const { log, plugins, workspaceProviders, instances, ...server } = options
  const selector = instances ? SdkInstances.provide(instances, yield* Effect.context<R>()) : undefined
  // The runtime builds on its own root fiber, so the host never inherits the caller's services, clock or trace.
  const overrides = [
    ...(selector ? [Instance.node.replace(SdkInstances.node(selector))] : []),
    ...(embed.overrides ?? []),
    ...(workspaceProviders ? [WorkspaceDriver.node.replace(WorkspaceDriver.registryNode(workspaceProviders))] : []),
  ]
  const routes = embed.profile
    ? embed.profile.routes(overrides)
    : createEmbeddedRoutes(
        {
          ...server,
          app: { ...server.app, name: server.app?.name ?? "sdk" },
          database: { path: ":memory:", ...server.database },
        },
        overrides,
      )
  const runtime = ManagedRuntime.make(
    Layer.effectContext(ServerFetch.build(routes.pipe(Layer.provideMerge(layer(log))))),
  )

  return yield* Effect.gen(function* () {
    const services = yield* runtime.contextEffect
    const sdkPlugins = Context.get(services, SdkPlugins.Service)
    for (const plugin of plugins ?? []) yield* sdkPlugins.register(plugin)
    // On the runtime, like the build, so recovery belongs to the runtime's scope as `runtime.runFork` did and never
    // s ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Interface = String /* RequestHandler> = Effect.Success<ReturnType<typeof create<never, H>>> */; // original: type Interface = RequestHandler> = Effect.Success<ReturnType<typeof create<never, H>>>

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"SdkInstances.Options<R>
  /**
   * @deprecated An HTTP listener option: the embedded host serves no browser, so nothing reads the allowlist but the
   * WebSocket origin checks. Removed in the next minor.
   */
  readonly cors?: ServerOptions["cors"]
  /** @deprecated The server's `ROMACODE_SIMULATE` switch, not an SDK option. Removed in the next minor. */
  readonly simulation?: ServerOptions["simulation"]
}

/** Host hooks for embedding romacode on a non-default runtime profile. */


type Routes = ReturnType<typeof createEmbeddedRoutes>

/**
 * A runtime profile's own server, such as `ServerWorkerd.routes` and `ServerWorkerd.serve`: the host still adds its
 * instances, plugins and workspace providers, and registers plugins between building and serving.
 */


function withPassword(fetch: typeof globalThis.fetch, password: string | undefined) {
  if (!password) return fetch
  const authorization = `Basic ${Base64.encode(`romacode:${password}`)}`
  return Object.assign(
    (input: RequestInfo | URL, init?: RequestInit) => {
      const request = new Request(input, init)
      request.headers.set("authorization", authorization)
      return fetch(request)
    },
    { preconnect: () => undefined },
  ) satisfies typeof globalThis.fetch
}"#;
