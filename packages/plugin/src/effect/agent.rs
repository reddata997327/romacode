//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/effect/agent.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { AgentApi } from "@romacode/client/effect/api"
//   import type { Agent } from "@romacode/schema/agent"
//   import type { Effect, Types } from "effect"
//   import type { Transform } from "./registration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type AgentEditor = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AgentDomain {
    pub transform: String /* Transform<AgentEditor> */,
    pub reload: String /* () => Effect.Effect<void> */,
}
