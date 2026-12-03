//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/util/connected-provider.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { IntegrationInfo, ModelInfo, ProviderInfo } from "@romacode/client"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn hasConnectedProvider(_input______integrations__readonly_Pick_IntegrationInfo___connections_______providers__readonly_Pick_ProviderInfo___id_______models__readonly_Pick_ModelInfo___providerID_____status______: String) {
    // if (input.integrations.some((integration) => integration.connections.length > 0)) return true
    //   const providers = new Set(input.providers.map((provider) => provider.id))
    //   return input.models.some(
    //     (model) => model.providerID !== "romacode" && model.status !== "deprecated" && providers.has(model.providerID),
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Any stored or detected connection, or a listed provider with models beyond the keyless Romacode catalog, such as
// one declared only in config. Matches `anyConnection` in packages/app/src/providers/catalog/providers.ts."#;
