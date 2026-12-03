//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/mini/fixture/catalog.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { spyOn } from "bun:test"
//   import type { LocationRef, ModelListOutput, RomacodeClient, ProviderListOutput } from "@romacode/client/promise"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns ProviderListOutput["data"][number]).
pub fn catalogProvider(_id: String, _name: String) {
    // return {
    //     id,
    //     name,
    //     activation: "auto",
    //     package: "",
    //   }
}
// Original TypeScript signature (returns ModelListOutput["data"][number]).
pub fn catalogModel(_input______id__string___modelID___string___providerID__string___name___string___context___number___variants___string____: String) {
    // return {
    //     id: input.id,
    //     modelID: input.modelID ?? input.id,
    //     providerID: input.providerID,
    //     name: input.name ?? input.id,
    //     capabilities: {
    //       tools: true,
    //       input: ["text"],
    //       output: ["text"],
    //     },
    //     variants: (input.variants ?? []).map((id) => ({ id })),
    //     time: { released: 1 },
    //     cost: [{ input: 0, output: 0, cache: { read: 0, write: 0 } }],
    //     status: "active",
    //     enabled: true,
    //     limit: { context: input.context ?? 128_000, output: 8_192 },
    //   }
}
pub fn stubCatalogLists(_sdk: RomacodeClient, _input________location___LocationRef_____providers___ProviderListOutput__data_______models___ModelListOutput__data___________: String) {
    // const location = {
    //     directory: input.location?.directory ?? "/tmp",
    //     workspaceID: input.location?.workspaceID,
    //     project: { id: "proj_1", directory: input.location?.directory ?? "/tmp" },
    //   }
    //   const empty = { location, data: [] }
    //
    //   return {
    //     provider: spyOn(sdk.provider, "list").mockResolvedValue({ location, data: input.providers ?? [] } as never),
    //     model: spyOn(sdk.model, "list").mockResolvedValue({ location, data: input.models ?? [] } as never),
    //     agent: spyOn(sdk.agent, "list").mockResolvedValue(empty as never),
    //     reference: spyOn(sdk.reference, "list").mockResolvedValue(empty as never),
    //     command: spyOn(sdk.command, "list").mockResolvedValue(empty as never),
    //     skill: spyOn(sdk.skill, "list").mockResolvedValue(empty as never),
    //   }
}
