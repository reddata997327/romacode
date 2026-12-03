//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/effect/websearch.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { WebSearch } from "@romacode/schema/websearch"
//   import type { WebSearchApi } from "@romacode/client/effect/api"
//   import type { Effect } from "effect"
//   import type { Transform } from "./registration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct WebSearchDefinition {
    pub id: String,
    pub name: String,
    pub execute: String /* (input: WebSearch.ProviderInput) => Effect.Effect<readonly WebSearch.Result[], unknown> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WebSearchDomain {
    pub transform: String /* Transform<WebSearchEditor> */,
    pub reload: String /* () => Effect.Effect<void> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WebSearchEditor {
    pub default: String /* { */,
}
