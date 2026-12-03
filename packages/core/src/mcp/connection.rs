//! Rust counterpart of the TypeScript module `romacode/packages/core/src/mcp/connection.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { AuthProvider } from "@modelcontextprotocol/client"
//   import type { Mcp } from "@romacode/schema/mcp"
//   import { absurd, Cause, Effect, Exit, Scope } from "effect"
//   import { FetchHttpClient } from "effect/http"
//   import { Environment } from "../environment/index.js"
//   import { KeyedMutex } from "../effect/keyed-mutex.js"
//   import type { McpClient } from "./client.js"
//   import { McpError } from "./errors.js"
//   import type { McpTarget } from "./target.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Failure = String /* Extract<Mcp.Status, { readonly status: "failed" | "needs_auth" }> */; // original: type Failure = Extract<Mcp.Status, { readonly status: "failed" | "needs_auth" }>
pub const KINDS: Vec<&str> = vec!["tools", "resources", "prompts", "skills"];
pub type Kind = String /* (typeof KINDS)[number] */; // original: type Kind = (typeof KINDS)[number]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Snapshot {
    pub tools: String /* ReadonlyArray<McpClient.Tool> */,
    pub instructions: String,
    pub skills: String /* ReadonlyArray<McpClient.Skill> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Events {
    pub connecting: String /* Effect.Effect<void> */,
    pub connected: String /* Effect.Effect<void> */,
    pub failed: String /* (failure: Failure, answered: boolean) => Effect.Effect<void> */,
    pub settled: String /* Effect.Effect<void> */,
    pub closed: String /* (failure: Failure, snapshot?: Snapshot) => Effect.Effect<void> */,
    pub expired: Option<String /* Effect.Effect<void> */>,
    pub changed: String /* (kind: Kind) => Effect.Effect<void> */,
    pub legacy: Option<String /* (version: string | undefined) => Effect.Effect<void> */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Spec {
    pub name: String,
    pub target: String /* McpTarget.Target */,
    pub directory: String,
    pub skills: Option<bool>,
    pub spec: Spec,
    pub shared: Option<bool>,
    pub elicitation: String /* McpClient.ElicitationHandler */,
    pub environment: String /* Environment.Interface */,
    pub fetch: String /* typeof globalThis.fetch */,
    pub lock: String /* <A, E>(effect: Effect.Effect<A, E>) => Effect.Effect<A, E> */,
    pub endpointLoads: String /* KeyedMutex.KeyedMutex<string> */,
    pub callbacks: String /* (effect: Effect.Effect<void>) => unknown */,
    pub fork: String /* (effect: Effect.Effect<void>) => unknown */,
    pub events: Events,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Input {
    pub spec: Spec,
    pub shared: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Catalog {
    pub resources: String /* ReadonlyArray<McpClient.Resource> */,
    pub templates: String /* ReadonlyArray<McpClient.ResourceTemplate> */,
}
pub const readCatalog_SOURCE: &str = r#"(client: McpClient.Connection): Effect.Effect<Catalog, Error> =>
  Effect.all(
    {
      resources: client.resources(),
      // Some servers declare resources without implementing template listing.
      templates: client.resourceTemplates().pipe(Effect.orElseSucceed(() => [])),
    },
    { concurrency: "unbounded" },
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Connection {
    pub client: String /* McpClient.Connection */,
    pub tools: String /* ReadonlyArray<McpClient.Tool> */,
    pub prompts: String /* ReadonlyArray<McpClient.Prompt> */,
    pub skills: String /* ReadonlyArray<McpClient.Skill> */,
    pub start: String /* Effect.Effect<void> */,
    pub stop: String /* Effect.Effect<void> */,
    pub recovering: String /* <A, E extends Error>( */,
    pub run: String /* (client: McpClient.Connection) => Effect.Effect<A, E>, */,
    pub catalog: String /* (client: McpClient.Connection) => Effect.Effect<Catalog, Error> */,
}
pub const invalid_SOURCE: &str = r#"(events: Events, error: McpError.InvalidConfigError): Connection => ({
  client: undefined,
  tools: undefined,
  prompts: undefined,
  skills: undefined,
  start: events.connecting.pipe(
    Effect.andThen(events.failed({ status: "failed", error: error.message }, false)),
    Effect.ensuring(events.settled),
  ),
  stop: Effect.void,
  recovering: (client, run) => run(client),
  catalog: readCatalog,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns Connection).
pub fn make(_input: Input) {
    // let state: State = { _tag: "Idle" }
    //   const current = (): Connected | undefined => {
    //     switch (state._tag) {
    //       case "Connected":
    //         return state
    //       case "Idle":
    //         return undefined
    //       default:
    //         return absurd(state)
    //     }
    //   }
    //   // Replaces a catalog listed by `client`, unless another connection has replaced it since.
    //   const update = (client: McpClient.Connection, catalogs: Partial<Pick<Connected, "tools" | "prompts" | "skills">>) => {
    //     const live = current()
    //     if (live?.client === client) state = { ...live, ...catalogs }
    //   }
    //
    //   // Runs a connection callback under the lock, dropping it if the connection is no longer the live
    //   // client, so late SDK callbacks cannot commit obsolete state.
    //   const whenLive =
    //     (client: McpClient.Connection) =>
    //     <E>(effect: Effect.Effect<void, E>) =>
    //       input.callbacks(
    //         Effect.suspend(() => (current()?.client === client ? effect : Effect.void)).pipe(input.lock, Effect.ignore),
    //       )
    //
    //   const refreshTools = (client: McpClient.Connection) =>
    //     client.tools().pipe(Effect.map((tools) => update(client, { tools })))
    //
    //   const refreshPrompts = (client: McpClient.Connection) =>
    //     client.prompts().pipe(
    //       Effect.map((prompts) => update(client, { prompts })),
    //       Effect.andThen(input.events.changed("prompts")),
    //     )
    //
    //   const refreshSkills = (client: McpClient.Connection) =>
    //     client.skills
    //       ? client.skills.list().pipe(
    //           Effect.map((skills) => update(client, { skills })),
    //           Effect.andThen(input.events.changed("skills")),
    //         )
    //       : Effect.void
    //
    //   // Re-establishes a connection whose HTTP session the server dropped, unless another path already
    //   // replaced it while this one waited for the lock.
    //   const recover = (client: McpClient.Connection) =>
    //     Effect.gen(function* () {
    //       if (current()?.client !== client) return
    //       yield* Effect.logInfo("mcp session expired, reconnecting", { server: input.spec.name })
    //       if (input.events.expired) yield* input.events.expired
    //       yield* stop
    //       yield* start
    //     }).pipe(input.lock)
    //
    //   // A request the server refused for authorization ends the connection in needs_auth, as a refused connect does, so the
    //   // status says so and later calls stop refreshing a token the server will not take.
    //   const refused = (client: McpClient.Connection, message: string) =>
    //     Effect.suspend(() =>
    //       current()?.client === client ? input.events.closed({ status: "needs_auth", error: message }) : Effect.void,
    //     ).pipe(input.lock)
    // // ... (truncated 153 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The catalogs a server can change, in the order a teardown announces them. */
/**
 * What a connection reports to its owner. Each runs inline, in order, so the owner can keep its own
 * state and publish in step with the connection.
 */




/** Everything about the server to connect to and what capabilities to negotiate with it. */
en an attempt owns its scope, so no exit leaves it open.
type State = { readonly _tag: "Idle" } | Connected

// What a handshake produced. A shared connection to a server older than 2026-07-28 stops before listing tools.
type Opened =
  | { readonly _tag: "Legacy"; readonly client: McpClient.Connection }
  | { readonly _tag: "Listed"; readonly client: McpClient.Connection; readonly tools: ReadonlyArray<McpClient.Tool> }

/** A server whose config could not be parsed: every attempt fails with the reason, and nothing ever connects. */"#;
