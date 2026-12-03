//! Rust counterpart of the TypeScript module `romacode/packages/sdk/src/internal/effect.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Romacode } from "@romacode/client/effect"
//   import { Session } from "@romacode/core/session"
//   import type { Workspace } from "@romacode/core/workspace"
//   import { Effect } from "effect"
//   import type { Config, Scope } from "effect"
//   import { FetchHttpClient, HttpClient } from "effect/http"
//   import type { CreateOptions, Interface } from "../effect/romacode"
//   import { EmbeddedHost } from "./host"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const create_SOURCE: &str = r#"<R = never>(
  options?: CreateOptions<R>,
  embed?: EmbeddedHost.EmbedOptions,
): Effect.Effect<Interface, Config.ConfigError | Error, Scope.Scope | R> =>
  Effect.map(createWithHost(options, embed), (created) => created.sdk)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const createWithHost_SOURCE: &str = r#"never, H extends EmbeddedHost.RequestHandler = EmbeddedHost.RequestHandler>(
  options?: CreateOptions<R>,
  embed?: EmbeddedHost.EmbedOptions<H>,
) => Effect.Effect<
  { readonly sdk: Interface"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** `Romacode.create` with the host hooks a runtime profile (such as workerd) needs. */
/** `create`, returning the host too. */
 readonly host: EmbeddedHost.Interface<H> },
  Config.ConfigError | Error,
  Scope.Scope | R
> = Effect.fn("Romacode.create")(function* <
  R = never,
  H extends EmbeddedHost.RequestHandler = EmbeddedHost.RequestHandler,
>(options: CreateOptions<R> = {}, embed: EmbeddedHost.EmbedOptions<H> = {}) {
  const host = yield* Effect.acquireRelease(EmbeddedHost.create(options, embed), (host) => Effect.promise(host.close))
  const httpClient = yield* HttpClient.HttpClient.pipe(Effect.provide(FetchHttpClient.layer))
  const client = yield* Romacode.make({ baseUrl: "http://romacode.local" }).pipe(
    Effect.provideService(
      HttpClient.HttpClient,
      // FetchHttpClient reads Fetch at request time; callers must not replace this host's in-process transport.
      HttpClient.transformResponse(httpClient, Effect.provideService(FetchHttpClient.Fetch, host.fetch)),
    ),
  )

  const sdk: Interface = {
    ...client,
    sessions: {
      ...client.session,
      create: host.sessions.create,
      get: (input: { readonly sessionID: Session.ID }) => host.sessions.get(input.sessionID),
      move: host.sessions.move,
    },
    events: client.event,
    workspace: {
      create: host.workspace.create,
      attach: host.workspace.attach,
      provision: ({ workspaceID }: { readonly workspaceID: Workspace.ID }) => host.workspace.provision(workspaceID),
      destroy: ({ workspaceID }: { readonly workspaceID: Workspace.ID }) => host.workspace.destroy(workspaceID),
      suspendIdle: host.workspace.suspendIdle,
    },
    plugin: Object.assign(host.plugins.register, client.plugin),
  }
  return { sdk, host }
})"#;
