//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/effect/provider.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ProviderApi } from "@romacode/client/effect/api"
//   import type { Model } from "@romacode/schema/model"
//   import type { Provider } from "@romacode/schema/provider"
//   import type { ConnectionInfo } from "@romacode/client"
//   import type { Effect, Types } from "effect"
//   import type { Transform } from "./registration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProviderRecord {
    pub provider: String /* Provider.Info */,
    pub models: String /* ReadonlyMap<string, Model.Info> */,
    pub sourceConnection: Option<ConnectionInfo>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProviderEditor {
    pub models: String /* { */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProviderDomain {
    pub transform: String /* Transform<ProviderEditor> */,
    pub reload: String /* () => Effect.Effect<void> */,
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Provider metadata and immutable source definitions, including inactive providers. */"#;
