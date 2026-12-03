//! Rust counterpart of the TypeScript module `romacode/packages/core/src/wellknown.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Integration } from "@romacode/schema/integration"
//   import { Context, Effect, Layer, Ref, Schema, Semaphore } from "effect"
//   import { HttpClient, HttpClientRequest, HttpClientResponse } from "effect/http"
//   import { isDeepStrictEqual } from "node:util"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { httpClient } from "@romacode/util/effect/app-node-platform"
//   import { Bus } from "./bus.js"
//   import { KV } from "./kv.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Auth = String; // original interface had only unsupported members
pub const Auth_SOURCE: &str = r#"Schema.Struct({
  command: Schema.Array(Schema.String),
  env: Schema.String,
}).annotate({ identifier: "WellKnown.Auth" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type RemoteConfig = String; // original interface had only unsupported members
pub const RemoteConfig_SOURCE: &str = r#"Schema.Struct({
  url: Schema.String,
  headers: Schema.optional(Schema.Record(Schema.String, Schema.String)),
}).annotate({ identifier: "WellKnown.RemoteConfig" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Config = String; // original interface had only unsupported members
pub const Config_SOURCE: &str = r#"Schema.Record(Schema.String, Schema.Json).annotate({ identifier: "WellKnown.Config" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Manifest = String; // original interface had only unsupported members
pub const Manifest_SOURCE: &str = r#"Schema.Struct({
  auth: Schema.optional(Auth),
  config: Schema.optional(Schema.NullOr(Config)),
  remote_config: Schema.optional(RemoteConfig),
}).annotate({ identifier: "WellKnown.Manifest" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ResolveInput {
    pub origin: String,
    pub variables: Option<String /* Readonly<Record<string, string>> */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Entry {
    pub origin: String,
    pub integrationID: String /* Integration.ID */,
    pub manifest: Manifest,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub entries: String /* () => Effect.Effect<readonly Entry[], Error> */,
    pub snapshot: Vec<String /* () => readonly Entry */>,
    pub refresh: String /* () => Effect.Effect<boolean, Error> */,
    pub add: String /* (origin: string) => Effect.Effect<Entry, Error> */,
    pub remove: String /* (origin: string) => Effect.Effect<void> */,
    pub resolve: String /* (entry: Entry, variables: Readonly<Record<string, string>>) => Effect.Effect<Config[], Error> */,
    pub cached: String /* (origin: string) => Effect.Effect<Config[]> */,
    pub clearCached: String /* (origin: string) => Effect.Effect<void> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const Event_SOURCE: &str = r#"{
  Updated: Bus.ephemeral({ type: "wellknown.updated", schema: {} }),
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const inspect_SOURCE: &str = r#"Effect.fn("WellKnown.inspect")(function* (origin: string) {
  const url = `${origin.replace(/\/+$/, "")}/.well-known/romacode`
  const http = HttpClient.filterStatusOk(yield* HttpClient.HttpClient)
  return yield* http.execute(HttpClientRequest.get(url).pipe(HttpClientRequest.acceptJson)).pipe(
    Effect.flatMap(HttpClientResponse.schemaBodyJson(Manifest)),
    Effect.timeout(requestTimeout),
    Effect.mapError((cause) => new Error(`Failed to load wellknown manifest from ${url}`, { cause })),
  )
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const resolve_SOURCE: &str = r#"Effect.fn("WellKnown.resolve")(function* (input: ResolveInput) {
  const manifest = yield* inspect(input.origin)
  return yield* resolveEntry(
    { origin: input.origin, integrationID: Integration.ID.make(input.origin.replace(/\/+$/, "")), manifest },
    input.variables ?? {},
  )
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"makeGlobalNode({ service: Service, layer, deps: [httpClient, KV.node, Bus.node] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const requestTimeout = "15 seconds"

const resolveEntry = Effect.fnUntraced(function* (entry: Entry, variables: Readonly<Record<string, string>>) {
  const configs = entry.manifest.config ? [entry.manifest.config] : []
  if (!entry.manifest.remote_config) return configs

  const substitute = (value: string) =>
    value.replace(/\{env:([^}]+)\}/g, (_, name: string) => variables[name] ?? process.env[name] ?? "")
  const url = substitute(entry.manifest.remote_config.url)
  const headers = Object.fromEntries(
    Object.entries(entry.manifest.remote_config.headers ?? {}).map(([key, value]) => [key, substitute(value)]),
  )
  const http = HttpClient.filterStatusOk(yield* HttpClient.HttpClient)
  const remote = yield* http
    .execute(HttpClientRequest.get(url).pipe(HttpClientRequest.acceptJson, HttpClientRequest.setHeaders(headers)))
    .pipe(
      Effect.flatMap(HttpClientResponse.schemaBodyJson(Config)),
      Effect.timeout(requestTimeout),
      Effect.mapError((cause) => new Error(`Failed to load wellknown remote config from ${url}`, { cause })),
    )
  if (Schema.is(Config)(remote.config)) return [...configs, remote.config]
  return [...configs, remote]
})

const sourcesKey = "wellknown:sources"
const Sources = Schema.Array(Schema.String)
const manifestKey = (origin: string) => `wellknown:manifest:${origin}`
const configKey = (origin: string) => `wellknown:config:${origin}`
const Configs = Schema.Array(Config)

const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const http = yield* HttpClient.HttpClient
    const kv = yield* KV.Service
    const bus = yield* Bus.Service
    const cache = yield* Ref.make(new Map<string, Entry>())
    const lock = Semaphore.makeUnsafe(1)
    const loadEntry = Effect.fn("WellKnown.loadEntry")(function* (origin: string) {
      const manifest = yield* inspect(origin).pipe(
        Effect.provideService(HttpClient.HttpClient, http),
        Effect.tap((manifest) => kv.set(manifestKey(origin), manifest)),
        // An unreachable source keeps its last manifest so its remote config still loads after a restart.
        Effect.catch((error) =>
          kv
            .get(manifestKey(origin))
            .pipe(
              Effect.flatMap((cached) =>
                Schema.is(Manifest)(cached)
                  ? Effect.logWarning("failed to load wellknown manifest", { origin, error }).pipe(Effect.as(cached))
                  : Effect.fail(error),
              ),
            ),
        ),
      )
      return { origin, integrationID: Integration.ID.make(origin), manifest }
    })

    const loadSource = (origin: string) =>
      loadEntry(origin).pipe(
        Effect.catch((error) =>
          Effect.logWarning("skipping wellknown source", { origin, error }).pipe(Effect.as(undefined)),
        ),
      )

    const readOrigins = kv.get(sourcesKey).pipe(Effect.map((value) => (Schema.is(Sources)(value) ? value : [])))

    const load = Effect.fn("WellKnown.load")(function* () {
      const origins = yield* readOrigins
      const current = yield* Ref.get(cache)
      const loaded = yield* Effect.forEach(origins, (origin) => {
        const cached = current.get(origin)
        if (cached) return Effect.succeed(cached)
        return loadSource(origin)
      })
      const entries = loaded.filter((entry) => entry !== undefined)
      yield* Ref.set(cache, new Map(entries.map((entry) => [entry.origin, entry])))
      return entries
    })

    const refresh = Effect.fn("WellKnown.refresh")(
      function* () {
        const origins = yield* readOrigins
        if (!origins.length) return false
        const entries = yield* Effect.forEach(origins, loadSource)
        const next = new Map(entries.filter((entry) => entry !== undefined).map((entry) => [entry.origin, entry]))
        const changed = !isDeepStrictEqual(Ref.getUnsafe(cache), next)
        if (!changed) return false
        yield* Ref.set(cache, next)
        yield* bus.publish(Event.Updated, {}, { global: true })
        return true
      },
      (effect) => lock.withPermit(effect),
    )

    return Service.of({
      entries: load,
      snapshot: () => Array.from(Ref.getUnsafe(cache).values()),
      refresh,
      add: Effect.fn("WellKnown.add")(
        function* (value) {
          const origin = value.replace(/\/+$/, "")
          const entry = yield* loadEntry(origin)
          if (!entry.manifest.auth) return yield* Effect.fail(new Error(`No authentication method found at ${origin}`))
          const origins = yield* readOrigins
          yield* kv.set(sourcesKey, Array.from(new Set([...origins, origin])))
          yield* Ref.update(cache, (current) => new Map(current).set(origin, entry))
          yield* bus.publish(Event.Updated, {}, { global: true })
          return entry
        },
        (effect, _value) => lock.withPermit(effect),
      ),
      remove: Effect.fn("WellKnown.remove")(
        function* (value) {
          const origin = value.replace(/\/+$/, "")
          const origins = yield* readOrigins
          yield* kv.set(
            sourcesKey,
            origins.filter((item) => item !== origin),
          )
          yield* kv.remove(manifestKey(origin))
          yield* kv.remove(configKey(origin))
          yield* Ref.update(cache, (current) => {
            const next = new Map(current)
            next.delete(origin)
            return next
          })
          yield* bus.publish(Event.Updated, {}, { global: true })
        },
        (effect, _value) => lock.withPermit(effect),
      ),
      resolve: Effect.fn("WellKnown.resolveEntry")(function* (entry, variables) {
        const configs = yield* resolveEntry(entry, variables).pipe(Effect.provideService(HttpClient.HttpClient, http))
        yield* kv.set(configKey(entry.origin), configs)
        return configs
      }),
      cached: Effect.fn("WellKnown.cached")(function* (origin) {
        const value = yield* kv.get(configKey(origin))
        return Schema.is(Configs)(value) ? [...valu"#;
