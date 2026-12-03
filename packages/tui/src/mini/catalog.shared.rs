//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/catalog.shared.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type {
//   import type { RunAgent, RunCommand, RunProvider, RunReference } from "./types"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns RunProvider[]).
pub fn runProviders(_providers: Vec<CurrentProvider>, _models: Vec<CurrentModel>) {
    // const grouped = new Map<string, RunProvider>()
    //
    //   for (const provider of providers) {
    //     grouped.set(provider.id, {
    //       id: provider.id,
    //       name: provider.name,
    //       models: {},
    //     })
    //   }
    //
    //   for (const model of models) {
    //     const provider = grouped.get(model.providerID) ?? {
    //       id: model.providerID,
    //       name: model.providerID,
    //       models: {},
    //     }
    //     const cost = defaultCost(model)
    //     provider.models[model.id] = {
    //       name: model.name,
    //       cost: cost === undefined ? undefined : { input: cost },
    //       limit: { context: model.limit.context },
    //       status: model.status,
    //       variants: Object.fromEntries((model.variants ?? []).map((variant) => [variant.id, {}])),
    //     }
    //     grouped.set(provider.id, provider)
    //   }
    //
    //   return [...grouped.values()]
}
// Original TypeScript signature (async in the original, returns Promise<RunAgent[]>).
pub fn loadRunAgents(_sdk: RomacodeClient, _ref: LocationRef, _signal: AbortSignal) {
    // const result = await sdk.agent.list(location(ref), ...requestOptions(signal))
    //   return result.data.map(runAgent)
}
// Original TypeScript signature (async in the original, returns Promise<RunCommand[]>).
pub fn loadRunCommands(_sdk: RomacodeClient, _ref: LocationRef, _signal: AbortSignal) {
    // const commands = await sdk.command.list(location(ref), ...requestOptions(signal))
    //   return commands.data.map(runCommand)
}
// Original TypeScript signature (async in the original, returns Promise<RunReference[]>).
pub fn loadRunReferences(_sdk: RomacodeClient, _ref: LocationRef, _signal: AbortSignal) {
    // const result = await sdk.reference.list(location(ref), ...requestOptions(signal))
    //   return result.data.filter((reference) => !reference.hidden)
}
// Original TypeScript signature (async in the original, returns Promise<RunProvider[]>).
pub fn loadRunProviders(_sdk: RomacodeClient, _ref: LocationRef, _signal: AbortSignal) {
    // const [providers, models] = await Promise.all([
    //     sdk.provider.list(location(ref), ...requestOptions(signal)),
    //     sdk.model.list(location(ref), ...requestOptions(signal)),
    //   ])
    //   return runProviders([...providers.data], [...models.data])
}
// Original TypeScript signature (returns [] | [).
pub fn requestOptions(_signal: AbortSignal) {
    // signal: AbortSignal
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type CurrentAgent = AgentListOutput["data"][number]
type CurrentCommand = CommandListOutput["data"][number]
type CurrentProvider = ProviderListOutput["data"][number]
type CurrentModel = ModelListOutput["data"][number]

function location(ref: LocationRef) {
  return {
    location: {
      directory: ref.directory,
    },
  }
}

function defaultCost(model: CurrentModel) {
  const picked = model.cost.find((cost) => cost.tier === undefined) ?? model.cost[0]
  if (!picked) return
  return model.cost.every((cost) => cost.input === 0) ? 0 : picked.input
}

function runAgent(input: CurrentAgent): RunAgent {
  return {
    id: input.id,
    name: input.name,
    description: input.description,
    color: input.color,
    mode: input.mode,
    hidden: input.hidden,
  }
}

function runCommand(input: CurrentCommand): RunCommand {
  return {
    name: input.name,
    description: input.description,
  }
}











] {
  return signal ? [{ signal }] : []
}"#;
