//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/effect/mcp.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { McpApi } from "@romacode/client/effect/api"
//   import type { Mcp } from "@romacode/schema/mcp"
//   import type { Effect, Types } from "effect"
//   import type { Transform } from "./registration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type MCPEditor = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MCPDomain {
    pub transform: String /* Transform<MCPEditor> */,
    pub reload: String /* () => Effect.Effect<void> */,
}
