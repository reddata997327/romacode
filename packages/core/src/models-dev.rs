//! Rust counterpart of the TypeScript module `romacode/packages/core/src/models-dev.ts`.
//!
//! The models.dev catalog adapter: decodes the models.dev snapshot into the
//! runtime's model/provider shapes. Only the fields the runtime reads are
//! decoded; unknown keys are ignored, and a model that doesn't match is
//! skipped rather than failing the whole catalog.
//!
//! Original imports:
//!   import { Effect, Schema, Option } from "effect"
//!   import { Model } from "@romacode/schema/model"
//!   import { Money } from "@romacode/schema/money"
//!   import { MediaInput } from "@romacode/schema/media"
//!   import { FreeformFormat } from "@romacode/schema/freeform"
//!   import { MaxTokensField } from "@romacode/schema/max-tokens"
//!   import { bundled } from "./models-dev/bundled.js"
//!   import { snapshot } from "./models-dev/snapshot.txt"
//!   import { v1 } from "./models-dev/v1.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::BTreeMap;

/// The model types the runtime keeps. Only chat models are offered for
/// sessions; the others are listed by type, realtime ones that answer in
/// speech also as voice models (TypeScript: `TYPES`).
pub const TYPES: [&str; 7] = ["chat", "decision", "image", "video", "realtime", "embedding", "transcription"];

/// The service tiers models.dev names, slowest first. Any other tier counts
/// as faster than the standard one (TypeScript: `TIERS`).
pub const TIERS: [&str; 5] = ["standby", "flex", "priority", "fast", "ultrafast"];

/// Tiers slower than the standard lane (TypeScript: `SLOWER`).
pub const SLOWER: [&str; 2] = ["standby", "flex"];

/// The tier rank of a named tier, or one past the standard lane when unknown
/// (TypeScript: `tierRank`).
pub fn tierRank(tier: &str) -> usize {
    TIERS
        .iter()
        .position(|known| *known == tier)
        .unwrap_or(TIERS.len())
}

/// How a model is asked for a service tier. The request code of each API puts
/// the `serviceTier` setting where that API reads it
/// (TypeScript: `tierRequest`).
pub fn tierRequest(protocol: &str, tier: &str) -> Option<(&'static str, String)> {
    match protocol {
        "openai" | "openai-responses" => {
            if tier == "flex" || tier == "priority" {
                Some(("service_tier", tier.to_string()))
            } else {
                None
            }
        }
        "anthropic" | "anthropic-messages" => {
            if tier == "priority" {
                Some(("service_tier", "auto".to_string()))
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Temporary stopgap until the official v2 models.dev API returns these by
/// default: the ChatGPT subscription sign-ins serve a subset of OpenAI's
/// models. They never become providers here: their model IDs are attached to
/// `openai` (TypeScript: `OPENAI_SUBSCRIPTIONS`).
pub const OPENAI_SUBSCRIPTIONS: [&str; 2] = ["openai-codex", "openai-chatgpt"];

/// These packages build their URL from provider settings (region, resource,
/// account, project...), which only happens when no baseURL is set. The
/// catalog's URL for them is a template or SDK default
/// (TypeScript: `BUILDS_OWN_URL`).
pub const BUILDS_OWN_URL: [&str; 12] = [
    "@romacode/ai/providers/amazon-bedrock",
    "@romacode/ai/providers/google-vertex",
    "@romacode/ai/providers/google-vertex-messages",
    "@romacode/ai/providers/azure",
    "@romacode/ai/providers/azure/responses",
    "@romacode/ai/providers/azure/messages",
    "@romacode/ai/providers/sap-ai-core",
    "@romacode/ai/providers/databricks",
    "@romacode/ai/providers/snowflake-cortex",
    "@romacode/ai/providers/cloudflare-ai-gateway",
    "@romacode/ai/providers/digitalocean",
    "@romacode/ai/providers/cloudflare-workers-ai",
];

/// Packages the runtime treats as interchangeable with the compatible
/// providers (TypeScript: `COMPATIBLE`).
pub const COMPATIBLE: [&str; 2] = [
    "@romacode/ai/providers/openai-compatible",
    "@romacode/ai/providers/anthropic-compatible",
];

/// Price per million tokens (TypeScript: `Money.USDPerMillionTokens`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Price {
    pub usd_per_million: f64,
}

/// The zero price (TypeScript: `zero`).
pub fn zero() -> Price {
    Price { usd_per_million: 0.0 }
}

/// A number scales every price below it; an object scales only the prices it
/// names (TypeScript: `Factor`).
#[derive(Debug, Clone, PartialEq)]
pub enum Factor {
    Scale(f64),
    Named(BTreeMap<String, f64>),
}

/// A provider's cost entry from the catalog (TypeScript: `SourceCost`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SourceCost {
    pub input: Option<Price>,
    pub output: Option<Price>,
    pub cache_read: Option<Price>,
    /// Cache write may be one price or per-tier prices.
    pub cache_write: Option<BTreeMap<String, Price>>,
}

/// A context-condition entry (TypeScript: `ContextCondition`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ContextCondition {
    pub gt: Option<f64>,
    pub gte: Option<f64>,
}

/// A model entry from the catalog (TypeScript: `SourceModel`).
#[derive(Debug, Clone, Default)]
pub struct SourceModel {
    pub id: String,
    pub name: Option<String>,
    pub family: Option<String>,
    pub kind: Option<String>,
    pub attachment: Option<bool>,
    pub reasoning: Option<bool>,
    pub temperature: Option<bool>,
    pub tool_call: Option<bool>,
    pub cost: Option<SourceCost>,
    pub limit: Option<SourceLimit>,
    pub status: Option<String>,
    pub modalities: Option<SourceModalities>,
    pub variants: BTreeMap<String, SourceVariant>,
}

/// A model's limits (TypeScript: the `limit` field).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SourceLimit {
    pub context: Option<i64>,
    pub output: Option<i64>,
}

/// Input/output modality lists (TypeScript: `modalities`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SourceModalities {
    pub input: Vec<String>,
    pub output: Vec<String>,
}

/// A named variant entry (TypeScript: `variants`).
#[derive(Debug, Clone, Default)]
pub struct SourceVariant {
    pub id: String,
    pub name: Option<String>,
}

/// A provider entry from the catalog (TypeScript: `SourceProvider`).
#[derive(Debug, Clone, Default)]
pub struct SourceProvider {
    pub id: String,
    pub name: Option<String>,
    pub npm: Option<String>,
    pub models: BTreeMap<String, SourceModel>,
    /// API entrypoints the provider exposes; each is decoded on its own and
    /// an entry this version doesn't understand is skipped
    /// (TypeScript: `SourceApi`).
    pub api: Vec<String>,
}

/// The decoded snapshot (TypeScript: `Snapshot`).
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    /// Providers keyed by ID.
    pub providers: BTreeMap<String, SourceProvider>,
}

/// A voice-capable model (TypeScript: `VoiceModel`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VoiceModel {
    pub providerID: String,
    pub modelID: String,
    pub name: String,
}

/// Decodes a raw JSON tree of providers into a `Snapshot`
/// (TypeScript: the `normalize` pipeline). Only the fields read are decoded;
/// unknown keys are ignored and mismatched models are skipped.
pub fn normalize(raw: &Json) -> Snapshot {
    let mut snapshot = Snapshot::default();
    let Some(providers) = raw.get("providers") else {
        return snapshot;
    };
    let Some(map) = providers.as_object() else {
        return snapshot;
    };
    for (provider_id, provider_value) in map {
        let mut provider = SourceProvider {
            id: provider_id.clone(),
            ..SourceProvider::default()
        };
        if let Some(name) = provider_value.get("name").and_then(Json::as_str) {
            provider.name = Some(name.to_string());
        }
        if let Some(npm) = provider_value.get("npm").and_then(Json::as_str) {
            provider.npm = Some(npm.to_string());
        }
        if let Some(api) = provider_value.get("api").and_then(Json::as_array) {
            provider.api = api
                .iter()
                .filter_map(|entry| entry.as_object().and_then(|entry| entry.get("id")).and_then(Json::as_str))
                .map(str::to_string)
                .collect();
        }
        if let Some(models) = provider_value.get("models").and_then(Json::as_object) {
            for (model_id, model_value) in models {
                if let Some(model) = decodeModel(model_id, model_value) {
                    provider.models.insert(model_id.clone(), model);
                }
            }
        }
        snapshot.providers.insert(provider_id.clone(), provider);
    }
    snapshot
}

/// Decodes one model entry; a model that doesn't match is skipped
/// (TypeScript: `decodeModel`).
fn decodeModel(id: &str, value: &Json) -> Option<SourceModel> {
    let mut model = SourceModel {
        id: id.to_string(),
        ..SourceModel::default()
    };
    model.name = value.get("name").and_then(Json::as_str).map(str::to_string);
    model.family = value.get("family").and_then(Json::as_str).map(str::to_string);
    let kind = value.get("type").and_then(Json::as_str);
    // A model whose type the runtime doesn't keep is skipped.
    match kind {
        Some(kind) if TYPES.contains(&kind) => model.kind = Some(kind.to_string()),
        Some(_) => return None,
        None => {}
    }
    model.status = value
        .get("status")
        .and_then(Json::as_str)
        .filter(|status| matches!(*status, "alpha" | "beta" | "deprecated"))
        .map(str::to_string);
    if let Some(limit) = value.get("limit").and_then(Json::as_object) {
        model.limit = Some(SourceLimit {
            context: limit.get("context").and_then(Json::as_number),
            output: limit.get("output").and_then(Json::as_number),
        });
    }
    if let Some(cost) = value.get("cost").and_then(Json::as_object) {
        model.cost = Some(SourceCost {
            input: cost.get("input").and_then(decodePrice),
            output: cost.get("output").and_then(decodePrice),
            cache_read: cost.get("cache_read").and_then(decodePrice),
            cache_write: cost.get("cache_write").and_then(decodePriceMap),
        });
    }
    if let Some(modalities) = value.get("modalities").and_then(Json::as_object) {
        model.modalities = Some(SourceModalities {
            input: modalities
                .get("input")
                .and_then(Json::as_array)
                .map(|items| items.iter().filter_map(Json::as_str).map(str::to_string).collect())
                .unwrap_or_default(),
            output: modalities
                .get("output")
                .and_then(Json::as_array)
                .map(|items| items.iter().filter_map(Json::as_str).map(str::to_string).collect())
                .unwrap_or_default(),
        });
    }
    Some(model)
}

/// Decodes a price (TypeScript: `Price` decode).
fn decodePrice(value: &Json) -> Option<Price> {
    value.as_number().map(|usd| Price { usd_per_million: usd })
}

/// Decodes per-tier cache-write prices (TypeScript: `CacheWrite` union).
fn decodePriceMap(value: &Json) -> Option<BTreeMap<String, Price>> {
    let map = value.as_object()?;
    let mut result = BTreeMap::new();
    for (tier, price) in map {
        result.insert(tier.clone(), decodePrice(price)?);
    }
    Some(result)
}

/// A minimal JSON tree for decoding the bundled snapshot without serde.
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(map) => map.get(key),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&BTreeMap<String, Json>> {
        match self {
            Json::Object(map) => Some(map),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&Vec<Json>> {
        match self {
            Json::Array(items) => Some(items),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::String(text) => Some(text),
            _ => None,
        }
    }

    pub fn as_number(&self) -> Option<i64> {
        match self {
            Json::Number(number) if *number >= 0.0 && number.fract() == 0.0 => Some(*number as i64),
            _ => None,
        }
    }
}

/// The release date of a model, in epoch milliseconds; 0 when unknown
/// (TypeScript: `released`).
pub fn released(date: &str) -> i64 {
    // ISO date (YYYY-MM-DD) to days-since-epoch milliseconds.
    let parts: Vec<&str> = date.split('-').collect();
    if parts.len() != 3 {
        return 0;
    }
    let (Ok(year), Ok(month), Ok(day)) = (
        parts[0].parse::<i64>(),
        parts[1].parse::<i64>(),
        parts[2].parse::<i64>(),
    ) else {
        return 0;
    };
    let days = days_from_civil(year, month, day);
    days * 86_400_000
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * m + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The most common value of a list (TypeScript: `mostCommon`).
pub fn mostCommon(values: &[&str]) -> Option<&str> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for value in values {
        *counts.entry(value).or_default() += 1;
    }
    counts
        .into_iter()
        .max_by_key(|(_, count)| *count)
        .map(|(value, _)| value)
}

/// Whether a catalog-named package exists in this build
/// (TypeScript: `loadable`). Newer catalogs may name entrypoints older
/// builds don't ship, so those count as no package.
pub fn loadable(entrypoint: Option<&str>, unknown: &std::collections::BTreeSet<String>) -> Option<String> {
    let entrypoint = entrypoint?;
    if unknown.contains(entrypoint) {
        return None;
    }
    Some(entrypoint.to_string())
}
