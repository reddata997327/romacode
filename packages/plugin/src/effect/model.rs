//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/effect/model.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ModelApi } from "@romacode/client/effect/api"
//   import type { Model } from "@romacode/schema/model"
//   import type { Effect, Types } from "effect"
//   import type { ProviderRecord } from "./provider.js"
//   import type { Transform } from "./registration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelEditor {
    pub default: String /* { */,
    pub provider: String /* { */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelDomain {
    pub transform: String /* Transform<ModelEditor> */,
    pub reload: String /* () => Effect.Effect<void> */,
}
