//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/promise/websearch.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { WebSearch } from "@romacode/schema/websearch"
//   import type { WebSearchApi } from "@romacode/client/promise/api"
//   import type { Transform } from "./registration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct WebSearchDefinition {
    pub id: String,
    pub name: String,
    pub execute: String /* ( */,
    pub input: String /* WebSearch.ProviderInput, */,
    pub context: String /* { readonly signal: AbortSignal }, */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WebSearchDomain {
    pub transform: String /* Transform<WebSearchEditor> */,
    pub reload: String /* () => Promise<void> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WebSearchEditor {
    pub default: String /* { */,
}
