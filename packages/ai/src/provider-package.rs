//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/provider-package.ts`.
//!
// Original imports:
//   import type { LanguageModel, ProviderOptions } from "./schema/index.js"
//   import type { CompactionOperations } from "./route/client.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::HashMap;

/// `LanguageModel` reference: provider + model pair used by every package API.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LanguageModel {
    pub provider_id: String,
    pub model_id: String,
}

/// `ProviderOptions`: per-request options a provider protocol reads.
pub type ProviderOptions = HashMap<String, String>;

/**
 * Flat, serializable settings for `model(modelID, settings)`. Each entrypoint
 * declares the connection keys it reads; every other key is a request option
 * for the route's protocol.
 */
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Settings {
    pub baseURL: Option<String>,
    pub headers: HashMap<String, String>,
    pub body: HashMap<String, String>,
}

/// Extra settings keys beyond the typed ones.
pub type ExtraSettings = HashMap<String, String>;

/// Which compaction operations a provider's route supports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompactionOperations {
    Endpoint,
    Trigger,
    EndpointAndTrigger,
    None,
}

/**
 * `Definition`: a provider package's default export. `model(modelID,
 * settings)` builds a `LanguageModel` for the route the package implements.
 */
#[derive(Clone)]
pub struct Definition {
    pub model: std::sync::Arc<dyn Fn(&str, &Settings) -> LanguageModel + Send + Sync>,
}

impl std::fmt::Debug for Definition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Definition").finish()
    }
}

/**
 * A provider's `model` export. Settings are optional when every key is
 * optional.
 */
#[derive(Clone)]
pub struct Model {
    pub model: std::sync::Arc<dyn Fn(&str, Option<&Settings>) -> LanguageModel + Send + Sync>,
}

impl std::fmt::Debug for Model {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Model").finish()
    }
}

/// Convenience builder used by provider entrypoints.
pub fn simple_model(provider_id: &str) -> Model {
    let provider_id = provider_id.to_string();
    Model {
        model: std::sync::Arc::new(move |model_id: &str, settings: Option<&Settings>| {
            let _ = settings;
            LanguageModel {
                provider_id: provider_id.clone(),
                model_id: model_id.to_string(),
            }
        }),
    }
}
