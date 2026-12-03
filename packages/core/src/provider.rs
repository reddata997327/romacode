//! Rust counterpart of the TypeScript module `romacode/packages/core/src/provider.ts`.
//!
//! The provider registry: provider definitions contributed by the catalog,
//! config and plugins, each carrying its model inventory. Includes the
//! built-in provider package table, request timeout resolution, and the
//! header/overlay merge helpers shared with model assembly.
//!
//! Original imports:
//!   import { Context, Effect, Layer, Option, Schema, Stream, Struct } from "effect"
//!   import { Provider } from "@romacode/schema/provider"
//!   import { Model } from "@romacode/schema/model"
//!   import { makeLocationNode } from "@romacode/util/effect/app-node"
//!   import { HttpTimeout } from "@romacode/ai/effect"
//!   import type { ProviderPackage } from "@romacode/ai/route"
//!   import { Npm } from "@romacode/util/npm"
//!   import type { DeepMutable } from "./schema.js"
//!   import { importModule, resolveModule } from "@romacode/util/runtime-import"
//!   import { Bus } from "./bus.js"
//!   import { Integration } from "./integration.js"
//!   import { State } from "./state.js"
//!   import { IntegrationConnection } from "./integration/connection.js"
//!   import { Location } from "./location.js"
//!   import { freeze } from "immer"
//!   import { AISDKNative } from "./aisdk-native.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Mutex;

/// Provider identifier (TypeScript: `Provider.ID`).
pub type ID = String;

/// Native `@romacode/ai/providers/*` entrypoints bundled with Core and
/// loadable by name from config (TypeScript: `builtins` / `builtinPackages`).
pub const BUILTIN_PACKAGES: [&str; 118] = [
    "@romacode/ai/providers/alibaba",
    "@romacode/ai/providers/alibaba/chat",
    "@romacode/ai/providers/alibaba/messages",
    "@romacode/ai/providers/alibaba/responses",
    "@romacode/ai/providers/alibaba/images",
    "@romacode/ai/providers/alibaba/embeddings",
    "@romacode/ai/providers/amazon-bedrock",
    "@romacode/ai/providers/amazon-bedrock/mantle",
    "@romacode/ai/providers/amazon-bedrock/mantle/chat",
    "@romacode/ai/providers/amazon-bedrock/mantle/messages",
    "@romacode/ai/providers/amazon-bedrock/mantle/responses",
    "@romacode/ai/providers/anthropic",
    "@romacode/ai/providers/anthropic-compatible",
    "@romacode/ai/providers/azure",
    "@romacode/ai/providers/azure/chat",
    "@romacode/ai/providers/azure/responses",
    "@romacode/ai/providers/azure/images",
    "@romacode/ai/providers/azure/embeddings",
    "@romacode/ai/providers/azure/messages",
    "@romacode/ai/providers/baseten",
    "@romacode/ai/providers/baseten/decisions",
    "@romacode/ai/providers/byteplus/videos",
    "@romacode/ai/providers/cerebras",
    "@romacode/ai/providers/cloudflare-ai-gateway",
    "@romacode/ai/providers/cloudflare-ai-gateway/decisions",
    "@romacode/ai/providers/cloudflare-workers-ai",
    "@romacode/ai/providers/cloudflare-workers-ai/decisions",
    "@romacode/ai/providers/cloudflare-workers-ai/images",
    "@romacode/ai/providers/cohere",
    "@romacode/ai/providers/cohere/chat",
    "@romacode/ai/providers/cohere/embeddings",
    "@romacode/ai/providers/deepinfra",
    "@romacode/ai/providers/deepinfra/embeddings",
    "@romacode/ai/providers/deepseek",
    "@romacode/ai/providers/digitalocean",
    "@romacode/ai/providers/digitalocean/decisions",
    "@romacode/ai/providers/digitalocean/embeddings",
    "@romacode/ai/providers/digitalocean/images",
    "@romacode/ai/providers/digitalocean/responses",
    "@romacode/ai/providers/fireworks",
    "@romacode/ai/providers/fireworks/embeddings",
    "@romacode/ai/providers/google",
    "@romacode/ai/providers/google/decisions",
    "@romacode/ai/providers/google/interactions",
    "@romacode/ai/providers/google/embeddings",
    "@romacode/ai/providers/google/images",
    "@romacode/ai/providers/google/videos",
    "@romacode/ai/providers/google-vertex",
    "@romacode/ai/providers/google-vertex/chat",
    "@romacode/ai/providers/google-vertex/gemini",
    "@romacode/ai/providers/google-vertex/interactions",
    "@romacode/ai/providers/google-vertex/messages",
    "@romacode/ai/providers/google-vertex/mistral",
    "@romacode/ai/providers/google-vertex/responses",
    "@romacode/ai/providers/google-vertex/embeddings",
    "@romacode/ai/providers/google-vertex/images",
    "@romacode/ai/providers/google-vertex-messages",
    "@romacode/ai/providers/groq",
    "@romacode/ai/providers/meta",
    "@romacode/ai/providers/meta/chat",
    "@romacode/ai/providers/meta/images",
    "@romacode/ai/providers/meta/messages",
    "@romacode/ai/providers/meta/responses",
    "@romacode/ai/providers/minimax",
    "@romacode/ai/providers/minimax/chat",
    "@romacode/ai/providers/minimax/images",
    "@romacode/ai/providers/minimax/messages",
    "@romacode/ai/providers/minimax/responses",
    "@romacode/ai/providers/minimax/videos",
    "@romacode/ai/providers/mistral",
    "@romacode/ai/providers/moonshot",
    "@romacode/ai/providers/moonshot/chat",
    "@romacode/ai/providers/moonshot/messages",
    "@romacode/ai/providers/moonshot/responses",
    "@romacode/ai/providers/openai",
    "@romacode/ai/providers/openai/chat",
    "@romacode/ai/providers/openai/responses",
    "@romacode/ai/providers/openai/images",
    "@romacode/ai/providers/openai/embeddings",
    "@romacode/ai/providers/openai-compatible",
    "@romacode/ai/providers/openai-compatible/responses",
    "@romacode/ai/providers/openai-compatible/images",
    "@romacode/ai/providers/openai-compatible/decisions",
    "@romacode/ai/providers/openai-compatible/embeddings",
    "@romacode/ai/providers/openai-compatible-responses",
    "@romacode/ai/providers/romacode/decisions",
    "@romacode/ai/providers/openrouter",
    "@romacode/ai/providers/openrouter/decisions",
    "@romacode/ai/providers/openrouter/embeddings",
    "@romacode/ai/providers/openrouter/images",
    "@romacode/ai/providers/openrouter/videos",
    "@romacode/ai/providers/openrouter/responses",
    "@romacode/ai/providers/togetherai",
    "@romacode/ai/providers/typesafe-ai/decisions",
    "@romacode/ai/providers/venice",
    "@romacode/ai/providers/venice/responses",
    "@romacode/ai/providers/volcengine/videos",
    "@romacode/ai/providers/vercel-ai-gateway",
    "@romacode/ai/providers/vercel-ai-gateway/chat",
    "@romacode/ai/providers/vercel-ai-gateway/messages",
    "@romacode/ai/providers/vercel-ai-gateway/responses",
    "@romacode/ai/providers/vercel-ai-gateway/decisions",
    "@romacode/ai/providers/vercel-ai-gateway/images",
    "@romacode/ai/providers/vercel-ai-gateway/embeddings",
    "@romacode/ai/providers/xai",
    "@romacode/ai/providers/xai/images",
    "@romacode/ai/providers/xai/videos",
    "@romacode/ai/providers/zai",
    "@romacode/ai/providers/zai/chat",
    "@romacode/ai/providers/zai/images",
    "@romacode/ai/providers/zai-coding-plan",
    "@romacode/ai/providers/zai-coding-plan/chat",
    "@romacode/ai/providers/zai-coding-plan/messages",
    "@romacode/ai/providers/zai-coding-plan/responses",
];

/// The built-in package set as a lookup structure
/// (TypeScript: `builtinPackages: ReadonlySet<string>`).
pub fn builtinPackages() -> BTreeSet<&'static str> {
    BUILTIN_PACKAGES.into_iter().collect()
}

/// Provider activation decided by availability
/// (TypeScript: `Provider.Info["activation"]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activation {
    Enabled,
    Disabled,
    Auto,
}

/// Load failure while importing a provider package (TypeScript: `LoadError`).
#[derive(Debug, Clone)]
pub struct LoadError {
    pub package: String,
    pub cause: String,
}

/// Applied to `headerTimeout` when provider settings leave it unset or
/// invalid (TypeScript: `DEFAULT_TIMEOUT_MS`).
pub const DEFAULT_TIMEOUT_MS: i64 = 300_000;

/// Replaces `DEFAULT_TIMEOUT_MS` for model families that can send no response
/// headers for minutes: Gemini while it thinks before a large tool call, and
/// DeepSeek while a request waits in its queue
/// (TypeScript: `LONG_HEADER_TIMEOUT_MS`).
pub const LONG_HEADER_TIMEOUT_MS: i64 = 600_000;

const LONG_HEADER_FAMILIES: [&str; 2] = ["gemini", "deepseek"];

/// Applied to `chunkTimeout` when provider settings leave it unset or
/// invalid; some providers stream nothing for minutes while they reason
/// (TypeScript: `DEFAULT_CHUNK_TIMEOUT_MS`).
pub const DEFAULT_CHUNK_TIMEOUT_MS: i64 = 900_000;

/// One timeout setting without a default; invalid values are dropped
/// (TypeScript: `timeout`).
pub fn timeout(value: &TimeoutValue) -> Option<i64> {
    match value {
        TimeoutValue::Millis(millis) if *millis > 0 => Some(*millis),
        _ => None,
    }
}

/// Raw timeout setting (number, or an arbitrary invalid value).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeoutValue {
    Millis(i64),
    Invalid,
}

/// Request timeouts from provider settings, resolved for every route.
/// `timeout` has no default; the model's catalog `family` (`gemini-pro`,
/// `deepseek-flash`, ...) picks the `headerTimeout` default
/// (TypeScript: `timeouts`).
pub fn timeouts(
    settings: &TimeoutSettings,
    family: Option<&str>,
) -> Timeouts {
    Timeouts {
        timeout: timeout(&settings.timeout),
        headerTimeout: timeout(&settings.headerTimeout).unwrap_or_else(|| {
            let long = family
                .map(|family| LONG_HEADER_FAMILIES.iter().any(|prefix| family.starts_with(prefix)))
                .unwrap_or(false);
            if long {
                LONG_HEADER_TIMEOUT_MS
            } else {
                DEFAULT_TIMEOUT_MS
            }
        }),
        chunkTimeout: timeout(&settings.chunkTimeout).unwrap_or(DEFAULT_CHUNK_TIMEOUT_MS),
    }
}

/// Provider settings relevant to timeouts (TypeScript: the settings record).
#[derive(Debug, Clone, Copy, Default)]
pub struct TimeoutSettings {
    pub timeout: TimeoutValue,
    pub headerTimeout: TimeoutValue,
    pub chunkTimeout: TimeoutValue,
}

/// Resolved request timeouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timeouts {
    pub timeout: Option<i64>,
    pub headerTimeout: i64,
    pub chunkTimeout: i64,
}

/// Request body encoding from provider or model settings; invalid values are
/// dropped (TypeScript: `encoding`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    Gzip,
    BR,
    None,
}

pub fn encoding(value: Option<&str>) -> Option<Encoding> {
    match value.map(str::to_ascii_lowercase).as_deref() {
        Some("gzip") => Some(Encoding::Gzip),
        Some("br") => Some(Encoding::BR),
        Some("none") => Some(Encoding::None),
        _ => None,
    }
}

/// Client TLS settings; an empty `cert` or `key` leaves it unset
/// (TypeScript: `tls`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tls {
    pub cert: String,
    pub key: String,
}

pub fn tls(cert: &str, key: &str) -> Option<Tls> {
    if cert.is_empty() || key.is_empty() {
        None
    } else {
        Some(Tls {
            cert: cert.to_string(),
            key: key.to_string(),
        })
    }
}

/// Provider info (TypeScript: `Provider.Info`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Info {
    pub id: ID,
    pub name: String,
    /// The provider package serving this provider's models.
    pub package: Option<String>,
    /// Canonical provider the gateway resolves to.
    pub canonical: Option<String>,
    pub activation: Activation,
    /// Settings overlay applied to every request.
    pub settings: Settings,
    /// Extra headers merged into every request.
    pub headers: BTreeMap<String, String>,
    /// Extra request-body overlay merged into every request.
    pub body: BTreeMap<String, String>,
    /// The integration this provider's access rides on, when any.
    pub integrationID: Option<String>,
}

/// Provider settings overlay (TypeScript: `Provider.Settings`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Settings {
    pub baseURL: Option<String>,
    pub apiKey: Option<String>,
    pub timeout: Option<i64>,
    pub headerTimeout: Option<i64>,
    pub chunkTimeout: Option<i64>,
    /// Free-form keys the runtime reads itself.
    pub extra: BTreeMap<String, String>,
}

/// Settings a model inherits from its provider
/// (TypeScript: `modelSettings`). The TypeScript omits provider-only keys;
/// here the timeout fields, which models can also set, are kept and the rest
/// is inherited wholesale.
pub fn modelSettings(settings: Option<&Settings>) -> Option<Settings> {
    settings.cloned()
}

/// The provider options: every settings key the runtime doesn't read itself
/// (TypeScript: `nativeSettings`).
pub fn nativeSettings(settings: &Settings) -> BTreeMap<String, String> {
    settings.extra.clone()
}

/// Merges two settings overlays, right winning (TypeScript:
/// `Provider.mergeOverlay`).
pub fn mergeOverlay(mut base: BTreeMap<String, String>, overlay: BTreeMap<String, String>) -> BTreeMap<String, String> {
    for (key, value) in overlay {
        base.insert(key, value);
    }
    base
}

/// Merges header maps, right winning (TypeScript: `mergeHeaders`).
pub fn mergeHeaders(mut base: BTreeMap<String, String>, overlay: BTreeMap<String, String>) -> BTreeMap<String, String> {
    for (key, value) in overlay {
        base.insert(key, value);
    }
    base
}

/// One provider definition with its model inventory
/// (TypeScript: `Definition`). Provider metadata owns its drafts; model
/// definitions remain immutable inputs.
#[derive(Debug, Clone, Default)]
pub struct Definition {
    pub provider: Info,
    /// Models keyed by model ID.
    pub models: BTreeMap<String, ModelRef>,
}

/// A model reference as stored inside a provider definition
/// (TypeScript: `Model.Info`'s fields the provider registry carries).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelRef {
    pub id: String,
    pub providerID: ID,
    pub name: String,
}

/// The availability snapshot (TypeScript: `Snapshot`).
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    pub records: BTreeMap<ID, Definition>,
    /// Providers whose access is currently usable.
    pub available: Vec<Definition>,
    /// Just the provider info of `available`, in the same order.
    pub providers: Vec<Info>,
}

/// Editor over the registry (TypeScript: `Editor`).
pub struct Editor<'a> {
    pub records: &'a mut BTreeMap<ID, Definition>,
}

impl<'a> Editor<'a> {
    pub fn list(&self) -> Vec<Definition> {
        self.records.values().cloned().collect()
    }

    pub fn get(&self, provider_id: &str) -> Option<Definition> {
        self.records.get(provider_id).cloned()
    }

    /// Adds or replaces a provider definition.
    pub fn add(&mut self, info: Info, models: Vec<ModelRef>) {
        let mut definition = Definition {
            provider: info.clone(),
            models: BTreeMap::new(),
        };
        for model in models {
            let mut model = model;
            // A foreign definition takes this provider's identity here
            // (TypeScript: `index`).
            if model.providerID != info.id {
                model.providerID = info.id.clone();
            }
            definition.models.insert(model.id.clone(), model);
        }
        self.records.insert(info.id, definition);
    }

    pub fn update(&mut self, provider_id: &str, update: impl FnOnce(&mut Info)) {
        let record = self
            .records
            .entry(provider_id.to_string())
            .or_insert_with(|| Definition {
                provider: Info {
                    id: provider_id.to_string(),
                    ..Info::default()
                },
                models: BTreeMap::new(),
            });
        update(&mut record.provider);
        record.provider.id = provider_id.to_string();
    }

    pub fn remove(&mut self, provider_id: &str) {
        self.records.remove(provider_id);
    }

    pub fn modelsSet(&mut self, provider_id: &str, models: Vec<ModelRef>) {
        let Some(record) = self.records.get_mut(provider_id) else {
            return;
        };
        record.models.clear();
        for model in models {
            record.models.insert(model.id.clone(), model);
        }
    }

    pub fn modelsRemove(&mut self, provider_id: &str, model_id: &str) {
        if let Some(record) = self.records.get_mut(provider_id) {
            record.models.remove(model_id);
        }
    }
}

/// Emitted when the provider catalog changes
/// (TypeScript: `Provider.Event.Updated`).
#[derive(Debug, Clone)]
pub struct EventUpdated;

/// The provider service (TypeScript: `Service`).
pub struct Service {
    state: Mutex<BTreeMap<ID, Definition>>,
}

impl Service {
    pub fn new() -> Service {
        Service {
            state: Mutex::new(BTreeMap::new()),
        }
    }

    /// Applies an editor function and reports the catalog change
    /// (TypeScript: `state.transform` + notify).
    pub fn transform(&self, update: impl FnOnce(&mut Editor<'_>)) -> EventUpdated {
        let mut state = self.state.lock().unwrap();
        let mut editor = Editor {
            records: &mut state,
        };
        update(&mut editor);
        EventUpdated
    }

    pub fn reload(&self) -> EventUpdated {
        EventUpdated
    }

    /// One provider's info (TypeScript: `get`).
    pub fn get(&self, provider_id: &str) -> Option<Info> {
        self.state
            .lock()
            .unwrap()
            .get(provider_id)
            .map(|record| record.provider.clone())
    }

    /// Every provider info (TypeScript: `all`).
    pub fn all(&self) -> Vec<Info> {
        self.state
            .lock()
            .unwrap()
            .values()
            .map(|record| record.provider.clone())
            .collect()
    }

    /// The availability snapshot (TypeScript: `snapshot`). A provider is
    /// available when its activation says so, or when it is `Auto` and
    /// contributes usable access of its own.
    pub fn snapshot(&self) -> Snapshot {
        let state = self.state.lock().unwrap();
        let records: BTreeMap<ID, Definition> = state.clone();
        let available: Vec<Definition> = records
            .values()
            .filter(|record| record.provider.activation != Activation::Disabled)
            .cloned()
            .collect();
        let providers = available.iter().map(|record| record.provider.clone()).collect();
        Snapshot {
            records,
            available,
            providers,
        }
    }
}

impl Default for Service {
    fn default() -> Self {
        Service::new()
    }
}

/// The `empty` provider template (TypeScript: `Info.empty(id)`).
pub fn emptyInfo(id: &str) -> Info {
    Info {
        id: id.to_string(),
        name: id.to_string(),
        activation: Activation::Auto,
        ..Info::default()
    }
}

/// Whether a settings map carries TLS client material
/// (TypeScript: `decodeTls` usage in config assembly).
pub fn settingsToTimeouts(settings: &HashMap<String, String>) -> TimeoutSettings {
    TimeoutSettings {
        timeout: parse_timeout(settings.get("timeout")),
        headerTimeout: parse_timeout(settings.get("headerTimeout")),
        chunkTimeout: parse_timeout(settings.get("chunkTimeout")),
    }
}

fn parse_timeout(value: Option<&String>) -> TimeoutValue {
    match value.and_then(|text| text.trim().parse::<i64>().ok()) {
        Some(millis) if millis > 0 => TimeoutValue::Millis(millis),
        _ => TimeoutValue::Invalid,
    }
}
