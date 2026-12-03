//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/acp/catalog.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { RomacodeClient, RomacodeEvent } from "@romacode/client/effect"
//   import type { Agent } from "@romacode/schema/agent"
//   import type { Command } from "@romacode/schema/command"
//   import type { Model } from "@romacode/schema/model"
//   import type { Provider } from "@romacode/schema/provider"
//   import type { Skill } from "@romacode/schema/skill"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Cause, Deferred, Effect, Exit, Schedule, Semaphore, Stream, SubscriptionRef } from "effect"
//   import { ACPError } from "./error"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const builtinCommands_SOURCE: &str = r#"new Map([
  ["compact", { description: "Compact the session", start: "compaction" as const }],
])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Catalog = String /* {
  readonly models: ReadonlyArray<Model.Info>
  readonly defaultModel: Model.Ref
  readonly modes: ReadonlyArray<{ id: Agent.ID */; // original: type Catalog = {
  readonly models: ReadonlyArray<Model.Info>
  readonly defaultModel: Model.Ref
  readonly modes: ReadonlyArray<{ id: Agent.ID
pub fn findModel(_models: String /* ReadonlyArray<Model.Info> */, _ref: String /* Model.Ref */) {
    // return models.find((model) => model.providerID === ref.providerID && model.id === ref.id)
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub get: String /* (cwd: string) => Effect.Effect<Catalog, ACPError.CatalogError> */,
    pub reload: String /* (cwd: string) => Effect.Effect<void, ACPError.CatalogError> */,
    pub changes: String /* (cwd: string) => Stream.Stream<Catalog, ACPError.CatalogError> */,
}
pub const make_SOURCE: &str = r#"Effect.fnUntraced(function* (client: RomacodeClient) {
  const scope = yield* Effect.scope
  const entries = new Map<string, Deferred.Deferred<Entry, ACPError.CatalogError>>()
  const connected = yield* Deferred.make<void>()

  // Requests queued behind a running load share the next one.
  const reload = (entry: Entry) =>
    Effect.suspend(() => {
      const target = ++entry.requestedGeneration
      return entry.lock.withPermit(
        Effect.suspend(() => {
          if (entry.loadedGeneration >= target) return Effect.void
          const generation = entry.requestedGeneration
          return load(client, entry.cwd).pipe(
            Effect.flatMap((next) => SubscriptionRef.set(entry.catalog, next)),
            Effect.ignore,
            Effect.andThen(
              Effect.sync(() => {
                entry.loadedGeneration = generation
              }),
            ),
          )
        }),
      )
    })

  // Subscribe before the first read so an update between the read and the subscription is not lost.
  yield* client.event.subscribe().pipe(
    Stream.runForEach((event) => {
      if (event.type === "server.connected") return Deferred.succeed(connected, undefined)
      if (!reloadOn.has(event.type)) return Effect.void
      const directory = event.location?.directory
      const targets = directory === undefined ? [...entries.values()] : [entries.get(FSUtil.resolve(directory))]
      return Effect.forEach(
        targets.filter((entry) => entry !== undefined), ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"name: string; description?: string }>
  readonly defaultModeID: Agent.ID
  readonly commands: ReadonlyArray<Command.Info>
  /** Skills whose ID no command or built-in command already claims. */
  readonly skills: ReadonlyArray<Skill.Info>
  readonly providerNames: ReadonlyMap<Provider.ID, string>
}





type Entry = {
  readonly cwd: string
  readonly catalog: SubscriptionRef.SubscriptionRef<Catalog>
  readonly lock: Semaphore.Semaphore
  requestedGeneration: number
  loadedGeneration: number
}

const reloadOn = new Set<RomacodeEvent["type"]>([
  "model.updated",
  "agent.updated",
  "command.updated",
  "skill.updated",
  "provider.updated",
])

const poll = Schedule.spaced("25 millis").pipe(Schedule.upTo({ duration: "5 seconds" }))

// A cold Location lists no plugins until activation finishes, and providers may still discover models after that.
const load = Effect.fn("cli.acp.catalog.load")(function* (client: RomacodeClient, cwd: string) {
  yield* client.plugin
    .list({ location: { directory: cwd } })
    .pipe(Effect.repeat({ until: (plugins) => plugins.data.length > 0, schedule: poll }), Effect.ignore)
  return yield* read(client, cwd).pipe(
    Effect.retry({ while: (error) => error._tag === "ACPCatalogNotReadyError", schedule: poll }),
  )
})

const read = Effect.fnUntraced(function* (client: RomacodeClient, cwd: string) {
  const location = { directory: cwd }
  const [modelResult, defaultResult, agentResult, commandResult, skillResult, providerResult] = yield* Effect.all(
    [
      client.model.list({ location }),
      client.model.default({ location }),
      client.agent.list({ location }),
      client.command.list({ location }),
      client.skill.list({ location }),
      client.provider.list({ location }),
    ],
    { concurrency: "unbounded" },
  ).pipe(Effect.mapError((cause) => new ACPError.CatalogLoadError({ cause })))
  const models = modelResult.data.filter((model) => model.enabled)
  const preferred = defaultResult.data
  // The parallel default read can name a model missing from this list.
  const defaultModel = preferred ? findModel(models, preferred) : models[0]
  if (!defaultModel) return yield* new ACPError.CatalogNotReadyError({ reason: "models" })
  const agents = agentResult.data.filter((agent) => agent.mode !== "subagent" && !agent.hidden)
  // Core lists its resolved default agent first, the same one a new session runs.
  const defaultAgent = agents[0]
  if (!defaultAgent) return yield* new ACPError.CatalogNotReadyError({ reason: "agents" })
  const commands = commandResult.data.filter((command) => !builtinCommands.has(command.name))
  const commandNames = new Set(commands.map((command) => command.name))
  return {
    models,
    defaultModel: {
      providerID: defaultModel.providerID,
      id: defaultModel.id,
      variant: defaultModel.variants.find((variant) => variant.id === "default")?.id,
    },
    modes: agents.map((agent) => ({ id: agent.id, name: agent.name, description: agent.description })),
    defaultModeID: defaultAgent.id,
    commands,
    skills: skillResult.data.filter((skill) => !builtinCommands.has(skill.id) && !commandNames.has(skill.id)),
    providerNames: new Map(providerResult.data.map((provider) => [provider.id, provider.name])),
  } satisfies Catalog
})"#;
