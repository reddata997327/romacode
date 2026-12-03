//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/model.ts`.
//!
//! Original imports:
//!   export * as Model from "./model.js"
//!   import { Schema, Struct } from "effect"
//!   import { optional, statics } from "./schema.js"
//!   import { Provider } from "./provider.js"
//!   import { Compatibility, MaxTokensField, MediaInput, ReasoningField } from "./model-compatibility.js"
//!   import { Money } from "./money.js"
//!   import { FreeformFormat } from "./tool.js"
//!   import { ephemeral, inventory } from "./event.js"

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

// ---------------------------------------------------------------------------
// Branded strings
// ---------------------------------------------------------------------------

/// `Model.ID`.
pub type ID = String;

/// `Model.VariantID`.
pub type VariantID = String;

/// `Model.Family`.
pub type Family = String;

/// `Money.USDPerMillionTokens` (from `./money.js`).
pub type USDPerMillionTokens = f64;

/// `Tool.FreeformFormat` (from `./tool.js`): "text" | "regex" | "lark".
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FreeformFormat {
    #[default]
    Text,
    Regex,
    Lark,
}

impl FreeformFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            FreeformFormat::Text => "text",
            FreeformFormat::Regex => "regex",
            FreeformFormat::Lark => "lark",
        }
    }
}

// ---------------------------------------------------------------------------
// Ref
// ---------------------------------------------------------------------------

/// `Model.Ref` - `"providerID/modelID"` (optionally `"providerID/modelID#variant"`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ref {
    pub id: ID,
    pub providerID: String,
    pub variant: Option<VariantID>,
}

impl Ref {
    /// `Model.Ref.parse` static.
    pub fn parse(input: &str) -> Result<Ref, String> {
        let provider_end = input.find('/').ok_or_else(|| format!("Invalid model reference: {input}"))?;
        if provider_end == 0 {
            return Err(format!("Invalid model reference: {input}"));
        }
        let provider_id = &input[..provider_end];
        let variant_start = input[provider_end + 1..].find('#').map(|i| i + provider_end + 1);
        let id_end = variant_start.unwrap_or(input.len());
        let id = &input[provider_end + 1..id_end];
        let variant = variant_start.map(|i| &input[i + 1..]);
        if id.is_empty() || provider_id.contains('#') || variant.map_or(false, |v| v.is_empty() || v.contains('#')) {
            return Err(format!("Invalid model reference: {input}"));
        }
        Ok(Ref {
            providerID: provider_id.to_string(),
            id: id.to_string(),
            variant: variant.map(|v| v.to_string()),
        })
    }

    /// Inverse of `parse`: the canonical string form.
    pub fn to_string_form(&self) -> String {
        let mut out = format!("{}/{}", self.providerID, self.id);
        if let Some(variant) = &self.variant {
            out.push('#');
            out.push_str(variant);
        }
        out
    }
}

// ---------------------------------------------------------------------------
// Event: model.updated (ephemeral)
// ---------------------------------------------------------------------------

pub const UPDATED_EVENT_TYPE: &str = "model.updated";

/// The `model.updated` ephemeral event payload.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Updated {
    pub id: String,
    pub created: f64,
    pub metadata: Option<Vec<(String, JsonValue)>>,
}

/// `Event.Definitions` inventory for this module.
pub const EVENT_DEFINITIONS: &[&str] = &[UPDATED_EVENT_TYPE];

// ---------------------------------------------------------------------------
// Type (open literal union)
// ---------------------------------------------------------------------------

/// What a model produces, from models.dev. Open-ended: new types keep being
/// added. Only chat models are offered for sessions; an unset type means
/// chat. Realtime models that answer in speech are offered as voice models.
///
/// The known literals are modeled as an enum; anything else is kept verbatim
/// in `Other(String)`, matching the `(string & {})` escape hatch.
#[derive(Debug, Clone, PartialEq)]
pub enum ModelType {
    Chat,
    Decision,
    Image,
    Video,
    Realtime,
    Embedding,
    Transcription,
    Other(String),
}

impl Default for ModelType {
    fn default() -> Self {
        ModelType::Other(String::new())
    }
}

impl ModelType {
    pub fn as_str(&self) -> &str {
        match self {
            ModelType::Chat => "chat",
            ModelType::Decision => "decision",
            ModelType::Image => "image",
            ModelType::Video => "video",
            ModelType::Realtime => "realtime",
            ModelType::Embedding => "embedding",
            ModelType::Transcription => "transcription",
            ModelType::Other(v) => v,
        }
    }

    pub fn parse(value: &str) -> ModelType {
        match value {
            "chat" => ModelType::Chat,
            "decision" => ModelType::Decision,
            "image" => ModelType::Image,
            "video" => ModelType::Video,
            "realtime" => ModelType::Realtime,
            "embedding" => ModelType::Embedding,
            "transcription" => ModelType::Transcription,
            other => ModelType::Other(other.to_string()),
        }
    }
}

// ---------------------------------------------------------------------------
// Settings and overlays
// ---------------------------------------------------------------------------

/// Opaque JSON value for record-shaped fields.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum JsonValue {
    #[default]
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

/// Request body compression (mirrors `Provider.Encoding`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Encoding {
    Zstd,
    Gzip,
    #[default]
    None,
}

/// `Model.Settings` - provider settings subset plus arbitrary model-level
/// options defined by provider packages (`StructWithRest` remainder).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Settings {
    /// Mirrors `Provider.Compaction`.
    pub compaction: Option<String>,
    /// Mirrors `Provider.Cache` (kept opaque; provider packages own the shape).
    pub cache: Option<JsonValue>,
    pub encoding: Option<Encoding>,
    /// The `StructWithRest` remainder: arbitrary model-level options.
    pub rest: Vec<(String, JsonValue)>,
}

/// `Model.Overlays` - optional per-model request overlays.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Overlays {
    pub settings: Option<Settings>,
    pub headers: Option<Vec<(String, String)>>,
    pub body: Option<Vec<(String, JsonValue)>>,
}

/// `Model.VariantSettings` - variants switch request settings. The prompt
/// cache belongs to the model, so a variant can't change it (no `cache` field).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VariantSettings {
    pub compaction: Option<String>,
    pub encoding: Option<Encoding>,
    pub rest: Vec<(String, JsonValue)>,
}

// ---------------------------------------------------------------------------
// Capabilities / Cost / Variant / Speed
// ---------------------------------------------------------------------------

/// `Model.Capabilities`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Capabilities {
    pub tools: bool,
    /// Freeform tool input formats advertised by the selected API. Absent or
    /// empty means JSON tools only.
    pub freeform: Option<Vec<FreeformFormat>>,
    pub input: Vec<String>,
    pub output: Vec<String>,
    /// Whether the model accepts a sampling temperature. Unknown when unset.
    pub temperature: Option<bool>,
}

impl Capabilities {
    /// `Capabilities.default` static.
    pub fn default_capabilities() -> Capabilities {
        Capabilities {
            tools: true,
            freeform: None,
            input: vec!["text".to_string(), "image".to_string()],
            output: vec!["text".to_string()],
            temperature: None,
        }
    }
}

/// Cost tier tag struct: `{ type: "context", size }`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CostTier {
    /// Always `"context"` in the original (`Schema.tag("context")`).
    pub size: i64,
}

/// `Model.Cost`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Cost {
    pub tier: Option<CostTier>,
    pub input: USDPerMillionTokens,
    pub output: USDPerMillionTokens,
    pub cache_read: USDPerMillionTokens,
    pub cache_write: USDPerMillionTokens,
}

/// `Model.Variant`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Variant {
    pub id: VariantID,
    pub overlays: Overlays,
    pub settings: Option<VariantSettings>,
}

/// `Model.Speed` - set on a model that is another model served faster or
/// slower, such as "gpt-5.5-fast" for "gpt-5.5". Clients offer it as a speed
/// of that model instead of listing it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Speed {
    /// The same provider's model at its standard speed.
    pub base: ID,
    /// The speed's name, such as "fast" or "flex".
    pub id: String,
    /// Whether it is faster than the standard speed. A slower speed trades
    /// latency for a lower price.
    pub faster: bool,
}

// ---------------------------------------------------------------------------
// Model status / limits / Info
// ---------------------------------------------------------------------------

/// `status`: "alpha" | "beta" | "deprecated" | "active".
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Status {
    Alpha,
    Beta,
    Deprecated,
    #[default]
    Active,
}

impl Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Status::Alpha => "alpha",
            Status::Beta => "beta",
            Status::Deprecated => "deprecated",
            Status::Active => "active",
        }
    }
}

/// `limit` struct.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Limit {
    pub context: i64,
    pub input: Option<i64>,
    pub output: i64,
}

/// `Model.Compatibility` (re-export of `./model-compatibility.js`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Compatibility {
    pub reasoningField: Option<String>,
    pub requireReasoning: Option<bool>,
    pub maxTokensField: Option<String>,
    pub requireFinishReason: Option<bool>,
    pub requireAssistantAfterTool: Option<bool>,
    pub supportsPromptCacheKey: Option<bool>,
    pub streamUsage: Option<bool>,
    pub cacheFormat: Option<String>,
    pub supportsThinkingBlockBinding: Option<bool>,
    pub supportsEffortUpdates: Option<bool>,
    pub supportsSystemUpdates: Option<bool>,
    pub mediaInput: Option<String>,
}

/// `Model.Info`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Info {
    pub id: ID,
    pub modelID: ID,
    pub providerID: String,
    pub canonical: Option<String>,
    pub r#type: Option<ModelType>,
    pub family: Option<Family>,
    pub name: String,
    pub compatibility: Option<Compatibility>,
    pub package: Option<String>,
    pub overlays: Overlays,
    pub capabilities: Capabilities,
    pub variants: Vec<Variant>,
    /// Experimental: may change without compatibility guarantees.
    pub experimental: Option<Experimental>,
    pub time: ModelTime,
    pub cost: Vec<Cost>,
    pub status: Status,
    pub enabled: bool,
    pub limit: Limit,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Experimental {
    pub speed: Option<Speed>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelTime {
    pub released: f64,
}

impl Info {
    /// `Info.default` static - the fallback model descriptor.
    pub fn default_model(providerID: &str, id: &str) -> Info {
        Info {
            id: id.to_string(),
            modelID: id.to_string(),
            providerID: providerID.to_string(),
            canonical: None,
            r#type: None,
            family: None,
            name: id.to_string(),
            compatibility: None,
            package: None,
            overlays: Overlays::default(),
            capabilities: Capabilities::default_capabilities(),
            variants: Vec::new(),
            experimental: None,
            time: ModelTime { released: 0.0 },
            cost: Vec::new(),
            status: Status::Active,
            enabled: true,
            limit: Limit {
                context: 200_000,
                input: None,
                output: 32_000,
            },
        }
    }

    /// Validation sketch for `Model.Info`.
    pub fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() {
            return Err("model id must not be empty".to_string());
        }
        if self.limit.context <= 0 || self.limit.output <= 0 {
            return Err("model limits must be positive".to_string());
        }
        Ok(())
    }
}
