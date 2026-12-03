//! Rust counterpart of the TypeScript module `romacode/packages/client/src/effect/index.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Effect } from "effect"
//   import type { Romacode } from "./client.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type RomacodeClient = String /* Effect.Success<ReturnType<typeof Romacode.make>> */; // original: type RomacodeClient = Effect.Success<ReturnType<typeof Romacode.make>>

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// TODO: Keep additional network capabilities inside Schema and Protocol as the client grows; /effect must never import
// Core or Server. Preserve these datatype exports so internal model reorganizations do not require caller migrations.




export type {
  AgentApi,
  AppApi,
  CommandApi,
  ConfigApi,
  EventApi,
  IntegrationApi,
  ModelApi,
  PluginApi,
  ProviderApi,
  ReferenceApi,
  RpcApi,
  RpcClient,
  WebSearchApi,
  SessionApi,
  SkillApi,
} from "./api.js"




























export type { RomacodeEvent } from "@romacode/protocol/groups/event""#;
