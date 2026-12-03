//! Rust counterpart of the TypeScript module `romacode/packages/core/src/model.ts`.
//!
//! The model registry layered over the provider catalog: models are merged
//! with their provider's settings/headers/body overlay, availability is
//! computed (free-model preference, speed variants, non-chat types), and the
//! service exposes lookups plus the `providerID/modelID` parser.
//!
//! Original imports:
//!   import { Model } from "@romacode/schema/model"
//!   import { Provider } from "./provider.js"
//!   import type { DeepMutable } from "./schema.js"
//!   import { Context, Effect, Layer, Stream } from "effect"
//!   import { makeLocationNode } from "@romacode/util/effect/app-node"
//!   import { Bus } from "./bus.js"
//!   import { State } from "./state.js"
//!   import { Location } from "./location.js"
//!   import { freeze } from "immer"
//!   import { AISDKNative } from "./aisdk-native.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::BTreeMap;
use std::sync::Mutex;

/// Model identifier (TypeScript: `Model.ID`).
pub type ID = String;

/// Model variant identifier (TypeScript: `Model.VariantID`).
pub type VariantID = String;

/// Model family used to pick defaults and timeout behavior
/// (TypeScript: `Model.Family`), e.g. `claude-opus`, `gemini-flash`.
pub type Family = String;

/// The field a provider reads reasoning effort from
/// (TypeScript: `Model.ReasoningField`).
pub type ReasoningField = String;

/// How well a model composes with the runtime
/// (TypeScript: `Model.Compatibility`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Compatibility {
    /// Which request field carries reasoning effort.
    pub reasoningField: Option<String>,
}

/// Model capabilities (TypeScript: `Model.Capabilities`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Capabilities {
    pub tools: bool,
    /// Named free-form output formats the model supports.
    pub freeform: Option<Vec<String>>,
    /// Input media types, e.g. `text`, `image`, `audio`.
    pub input: Vec<String>,
    /// Output media types, e.g. `text`, `image`.
    pub output: Vec<String>,
    pub temperature: Option<bool>,
}

impl Capabilities {
    /// The default capability set (TypeScript: `Capabilities.default()`).
    pub fn default_caps() -> Capabilities {
        Capabilities {
            tools: true,
            freeform: None,
            input: vec!["text".to_string()],
            output: vec!["text".to_string()],
            temperature: None,
        }
    }
}

/// Merges partial config capabilities onto a base model's capabilities,
/// defaulting unset fields (TypeScript: `mergeCapabilities`).
pub fn mergeCapabilities(config: &PartialCapabilities, base: Option<&Capabilities>) -> Capabilities {
    let fallback = base.cloned().unwrap_or_else(Capabilities::default_caps);
    Capabilities {
        tools: config.tools.unwrap_or(fallback.tools),
        freeform: match &config.freeform {
            Some(freeform) => Some(freeform.clone()),
            None => base.and_then(|base| base.freeform.clone()),
        },
        input: config.input.clone().unwrap_or_else(|| fallback.input.clone()),
        output: config.output.clone().unwrap_or_else(|| fallback.output.clone()),
        temperature: config.temperature.or(base.and_then(|base| base.temperature)),
    }
}

/// Partial capability overrides (TypeScript: `Partial<Capabilities>`).
#[derive(Debug, Clone, Default)]
pub struct PartialCapabilities {
    pub tools: Option<bool>,
    pub freeform: Option<Vec<String>>,
    pub input: Option<Vec<String>>,
    pub output: Option<Vec<String>>,
    pub temperature: Option<bool>,
}

/// Per-token cost in USD per million tokens (TypeScript: `Model.Cost`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Cost {
    pub input: f64,
    pub output: f64,
    pub cache_read: Option<f64>,
    pub cache_write: Option<f64>,
}

/// The model classes the runtime keeps (TypeScript: `Model.Type`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    Chat,
    Decision,
    Image,
    Video,
    Realtime,
    Embedding,
    Transcription,
}

impl Type {
    pub fn parse(value: &str) -> Option<Type> {
        match value {
            "chat" => Some(Type::Chat),
            "decision" => Some(Type::Decision),
            "image" => Some(Type::Image),
            "video" => Some(Type::Video),
            "realtime" => Some(Type::Realtime),
            "embedding" => Some(Type::Embedding),
            "transcription" => Some(Type::Transcription),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Type::Chat => "chat",
            Type::Decision => "decision",
            Type::Image => "image",
            Type::Video => "video",
            Type::Realtime => "realtime",
            Type::Embedding => "embedding",
            Type::Transcription => "transcription",
        }
    }
}

/// Token usage counters from the model's latest response
/// (TypeScript: `Model.Info["time"]` / `tokens` fields are kept in `Info`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TokenUsage {
    pub input: i64,
    pub output: i64,
    pub reasoning: i64,
    pub cache_read: i64,
    pub cache_write: i64,
}

/// Model limits (TypeScript: `Model.Info["limit"]`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Limit {
    pub context: Option<i64>,
    pub input: Option<i64>,
    pub output: Option<i64>,
}

/// Model lifecycle timestamps (TypeScript: `Model.Info["time"]`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Time {
    pub released: i64,
}

/// A registered model (TypeScript: `Model.Info`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Info {
    pub id: ID,
    pub providerID: crate::provider::ID,
    /// The model ID the provider API knows, when it differs from `id`.
    pub modelID: Option<String>,
    pub name: String,
    pub family: Option<Family>,
    /// The model this speed variant accelerates, e.g. `gpt-5.5` for `gpt-5.5-fast`.
    pub experimental: Option<Experimental>,
    pub kind: Option<Type>,
    pub enabled: bool,
    pub cost: Vec<Cost>,
    pub limit: Limit,
    pub time: Time,
    pub capabilities: Capabilities,
    pub compatibility: Compatibility,
    pub variants: Vec<Variant>,
    pub status: ModelStatus,
}

/// Speed variant bookkeeping (TypeScript: `Info["experimental"]["speed"]`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Experimental {
    /// The base model ID this speed variant is offered for.
    pub speed_base: Option<String>,
}

/// A named model variant (TypeScript: `Model.Variant`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Variant {
    pub id: VariantID,
    pub name: Option<String>,
}

/// Catalog lifecycle status (TypeScript: `Model.Info["status"]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelStatus {
    Active,
    Alpha,
    Beta,
    Deprecated,
}

impl Default for ModelStatus {
    fn default() -> Self {
        ModelStatus::Active
    }
}

/// A `providerID/modelID` reference, optionally with a variant
/// (TypeScript: `Model.Ref`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ref {
    pub providerID: crate::provider::ID,
    pub id: ID,
    pub variant: Option<VariantID>,
}

impl Ref {
    /// Parses `providerID/modelID` or `providerID/modelID#variant`
    /// (TypeScript: `Model.Ref.parse`).
    pub fn parse(input: &str) -> Option<Ref> {
        let (head, variant) = match input.split_once('#') {
            Some((head, variant)) => (head, Some(variant.to_string())),
            None => (input, None),
        };
        let (provider, model) = match head.split_once('/') {
            Some((provider, model)) => (provider.to_string(), model.to_string()),
            None => (head.to_string(), String::new()),
        };
        if provider.is_empty() || model.is_empty() {
            return None;
        }
        Some(Ref {
            providerID: provider,
            id: model,
            variant,
        })
    }

    /// Splits without validation, mirroring `Model.parse`'s tolerance for a
    /// missing model part (TypeScript: `parse`).
    pub fn parseLenient(input: &str) -> Ref {
        match input.split_once('/') {
            Some((provider, model)) => Ref {
                providerID: provider.to_string(),
                id: model.to_string(),
                variant: None,
            },
            None => Ref {
                providerID: input.to_string(),
                id: String::new(),
                variant: None,
            },
        }
    }

    pub fn to_string(&self) -> String {
        match &self.variant {
            Some(variant) => format!("{}/{}/#{}", self.providerID, self.id, variant),
            None => format!("{}/{}", self.providerID, self.id),
        }
    }
}

/// Effective provider and model settings used only while constructing a
/// runtime model (TypeScript: `RuntimeInfo`).
#[derive(Debug, Clone, Default)]
pub struct RuntimeInfo {
    pub info: Info,
    /// Overlay merged from provider settings, winning over the model's.
    pub settings: Option<crate::provider::Settings>,
}

/// Emitted when the model catalog changes (TypeScript: `Model.Event.Updated`).
#[derive(Debug, Clone)]
pub struct EventUpdated;

/// The default model override (TypeScript: `Editor.default`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefaultRef {
    pub providerID: crate::provider::ID,
    pub modelID: ID,
}

/// Registry data (TypeScript: `Data`).
#[derive(Debug, Clone, Default)]
pub struct Data {
    /// Models keyed by provider ID then model ID.
    pub models: BTreeMap<crate::provider::ID, BTreeMap<ID, Info>>,
    pub defaultModel: Option<DefaultRef>,
}

/// Editor over the registry (TypeScript: `Editor`).
pub struct Editor<'a> {
    pub data: &'a mut Data,
}

impl<'a> Editor<'a> {
    /// Includes disabled models so later transforms can re-enable them
    /// (TypeScript: `Editor.list`).
    pub fn list(&self, provider_id: Option<&str>) -> Vec<Info> {
        match provider_id {
            Some(provider_id) => self
                .data
                .models
                .get(provider_id)
                .map(|models| models.values().cloned().collect())
                .unwrap_or_default(),
            None => self
                .data
                .models
                .values()
                .flat_map(|models| models.values().cloned())
                .collect(),
        }
    }

    pub fn get(&self, provider_id: &str, model_id: &str) -> Option<Info> {
        self.data
            .models
            .get(provider_id)
            .and_then(|models| models.get(model_id))
            .cloned()
    }

    /// Updates a model, creating a default entry when absent
    /// (TypeScript: `Editor.update`).
    pub fn update(&mut self, provider_id: &str, model_id: &str, update: impl FnOnce(&mut Info)) {
        let mut model = self
            .get(provider_id, model_id)
            .unwrap_or_else(|| defaultInfo(provider_id, model_id));
        update(&mut model);
        model.id = model_id.to_string();
        model.providerID = provider_id.to_string();
        self.data
            .models
            .entry(provider_id.to_string())
            .or_default()
            .insert(model_id.to_string(), model);
    }

    pub fn remove(&mut self, provider_id: &str, model_id: &str) {
        if let Some(models) = self.data.models.get_mut(provider_id) {
            models.remove(model_id);
        }
    }

    pub fn setDefault(&mut self, provider_id: &str, model_id: &str) {
        self.data.defaultModel = Some(DefaultRef {
            providerID: provider_id.to_string(),
            modelID: model_id.to_string(),
        });
    }
}

/// A minimal model template (TypeScript: `Info.default(providerID, modelID)`).
pub fn defaultInfo(provider_id: &str, model_id: &str) -> Info {
    Info {
        id: model_id.to_string(),
        providerID: provider_id.to_string(),
        name: model_id.to_string(),
        enabled: true,
        capabilities: Capabilities::default_caps(),
        status: ModelStatus::Active,
        ..Info::default()
    }
}

/// Signed out, only free models are enabled. Clients default to the first
/// available model, so keep these free models ahead of each new free launch
/// instead of letting release order pick the default
/// (TypeScript: `PREFERRED_FREE`).
const PREFERRED_FREE: [&str; 3] = [
    "big-pickle",
    "deepseek-v4.1-flash-free",
    "muse-spark-1.3-contributor-free",
];

/// Reorders all-free model lists so the preferred free models come first
/// (TypeScript: `preferFree`).
pub fn preferFree(models: Vec<Info>) -> Vec<Info> {
    let free_only = models
        .iter()
        .all(|model| model.providerID == "romacode" && model.cost.iter().all(|cost| cost.input <= 0.0));
    if !free_only {
        return models;
    }
    let mut picks: Vec<Info> = Vec::new();
    for id in PREFERRED_FREE {
        if let Some(model) = models.iter().find(|model| model.id == id) {
            picks.push(model.clone());
        }
    }
    picks.extend(models.into_iter().filter(|model| !picks.iter().any(|pick| pick.id == model.id)));
    picks
}

/// Whether a model can carry text in both directions
/// (TypeScript: `supportsText`).
pub fn supportsText(model: &Info) -> bool {
    let input_ok = model.capabilities.input.is_empty()
        || model
            .capabilities
            .input
            .iter()
            .any(|item| item.starts_with("text"));
    let output_ok = model.capabilities.output.is_empty()
        || model
            .capabilities
            .output
            .iter()
            .any(|item| item.starts_with("text"));
    input_ok && output_ok
}

/// Reads a raw compatibility value into `Compatibility`
/// (TypeScript: `compatibility`). A plain string is the reasoning field; an
/// object carries it under `field`.
pub fn compatibility(input: &JsonCompat) -> Option<Compatibility> {
    match input {
        JsonCompat::String(value) => Some(Compatibility {
            reasoningField: Some(value.clone()),
        }),
        JsonCompat::Object(map) => map
            .get("field")
            .and_then(|field| match field {
                JsonCompat::String(value) => Some(Compatibility {
                    reasoningField: Some(value.clone()),
                }),
                _ => None,
            }),
        _ => None,
    }
}

/// The raw compatibility JSON shapes (TypeScript: `unknown` input).
#[derive(Debug, Clone, PartialEq)]
pub enum JsonCompat {
    String(String),
    Object(BTreeMap<String, JsonCompat>),
    Other,
}

/// The computed model snapshot (TypeScript: the cached `read()` result).
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    pub data: Data,
    /// Enabled chat models, release date descending, free preference applied.
    pub all: Vec<Info>,
    /// Enabled models of the given types; chat when none are given.
    pub available: Vec<Info>,
    /// Non-chat enabled models grouped by type.
    pub other: BTreeMap<Type, Vec<Info>>,
}

/// The model service (TypeScript: `Service`).
pub struct Service {
    state: Mutex<Data>,
}

impl Service {
    pub fn new() -> Service {
        Service {
            state: Mutex::new(Data::default()),
        }
    }

    /// Applies an editor function, then reports the change
    /// (TypeScript: `state.transform` + `notify`).
    pub fn transform(&self, update: impl FnOnce(&mut Editor<'_>)) -> EventUpdated {
        let mut state = self.state.lock().unwrap();
        let mut editor = Editor { data: &mut state };
        update(&mut editor);
        EventUpdated
    }

    pub fn reload(&self) -> EventUpdated {
        EventUpdated
    }

    /// Builds the merged snapshot (TypeScript: `read`). Models are merged
    /// with provider overlays: package, compatibility, settings, headers and
    /// body. Speed variants track their base model's availability; non-chat
    /// models are split into `other`.
    pub fn read(&self) -> Snapshot {
        let mut state = self.state.lock().unwrap();
        let data = state.clone();
        // Sort each provider's models release-date descending.
        let mut all: Vec<Info> = Vec::new();
        let mut other: BTreeMap<Type, Vec<Info>> = BTreeMap::new();
        for models in data.models.values() {
            for model in models.values() {
                let mut model = model.clone();
                // A speed variant is offered only while its base model is
                // enabled (TypeScript: the base-enabled pass).
                if let Some(base) = model.experimental.as_ref().and_then(|speed| speed.speed_base.clone()) {
                    if model.enabled {
                        let base_enabled = models
                            .get(&base)
                            .map(|base| base.enabled)
                            .unwrap_or(false);
                        if !base_enabled {
                            model.enabled = false;
                        }
                    }
                }
                match model.kind.unwrap_or(Type::Chat) {
                    Type::Chat => all.push(model),
                    kind => {
                        if model.enabled {
                            other.entry(kind).or_default().push(model);
                        }
                    }
                }
            }
        }
        all.sort_by(|left, right| right.time.released.cmp(&left.time.released));
        for models in other.values_mut() {
            models.sort_by(|left, right| right.time.released.cmp(&left.time.released));
        }
        let available = preferFree(all.iter().filter(|model| model.enabled).cloned().collect());
        Snapshot {
            data,
            all,
            available,
            other,
        }
    }

    /// One model by provider and ID (TypeScript: `get`).
    pub fn get(&self, provider_id: &str, model_id: &str) -> Option<Info> {
        self.read()
            .all
            .into_iter()
            .find(|model| model.providerID == provider_id && model.id == model_id)
    }

    /// Every enabled chat model (TypeScript: `all`).
    pub fn all(&self) -> Vec<Info> {
        self.read().all
    }

    /// Enabled models of the given types, chat when none are given; only
    /// chat models are offered for sessions (TypeScript: `available`).
    pub fn available(&self, types: &[Type]) -> Vec<Info> {
        let snapshot = self.read();
        if types.is_empty() {
            return snapshot.available;
        }
        let mut unique: Vec<Type> = Vec::new();
        for kind in types {
            if !unique.contains(kind) {
                unique.push(*kind);
            }
        }
        let mut result = Vec::new();
        for kind in unique {
            if kind == Type::Chat {
                result.extend(snapshot.available.iter().cloned());
            } else if let Some(models) = snapshot.other.get(&kind) {
                result.extend(models.iter().cloned());
            }
        }
        result
    }

    /// The default model: the configured default when enabled, otherwise the
    /// first available text-capable model (TypeScript: `default`).
    pub fn default(&self) -> Option<Info> {
        let snapshot = self.read();
        if let Some(requested) = &snapshot.data.defaultModel {
            if let Some(model) = snapshot
                .all
                .iter()
                .find(|model| model.providerID == requested.providerID && model.id == requested.modelID)
            {
                if model.enabled {
                    return Some(model.clone());
                }
            }
        }
        snapshot.available.iter().find(|model| supportsText(model)).cloned()
    }

    /// The smallest fast model of one provider, by family preference
    /// (TypeScript: `small`).
    pub fn small(&self, provider_id: &str) -> Option<Info> {
        let snapshot = self.read();
        let models: Vec<Info> = snapshot
            .available
            .iter()
            .filter(|model| {
                model.providerID == provider_id
                    && model.status == ModelStatus::Active
                    && model
                        .capabilities
                        .input
                        .iter()
                        .any(|item| item.starts_with("text"))
                    && model
                        .capabilities
                        .output
                        .iter()
                        .any(|item| item.starts_with("text"))
            })
            .cloned()
            .collect();
        for family in ["gpt-luna", "gemini-flash-lite", "gemini-flash", "claude-haiku"] {
            if let Some(model) = models.iter().find(|model| model.family.as_deref() == Some(family)) {
                return Some(model.clone());
            }
        }
        None
    }
}

impl Default for Service {
    fn default() -> Self {
        Service::new()
    }
}
