//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/provider.ts`.
//!
//! Original imports:
//!   export * as Provider from "./provider.js"
//!   import { Effect, Schema } from "effect"
//!   import { Integration } from "./integration.js"
//!   import { ProviderCompatibility } from "./model-compatibility.js"
//!   import { optional, statics } from "./schema.js"
//!   import { ephemeral, inventory } from "./event.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// ---------------------------------------------------------------------------
// ID
// ---------------------------------------------------------------------------

/// `Provider.ID` - a branded provider identifier string.
pub type ID = String;

/// Well-known provider IDs exposed as statics on the original schema.
pub mod well_known_ids {
    pub const ROMACODE: &str = "romacode";
    pub const ANTHROPIC: &str = "anthropic";
    pub const OPENAI: &str = "openai";
    pub const GOOGLE: &str = "google";
    pub const GOOGLE_VERTEX: &str = "google-vertex";
    pub const GITHUB_COPILOT: &str = "github-copilot";
    pub const CLAUDE_AGENT: &str = "claude-agent";
    pub const AMAZON_BEDROCK: &str = "amazon-bedrock";
    pub const AZURE: &str = "azure";
    pub const OPENROUTER: &str = "openrouter";
    pub const MISTRAL: &str = "mistral";
    pub const GITLAB: &str = "gitlab";

    /// All well-known IDs in the declaration order of the original statics.
    pub const ALL: &[&str] = &[
        ROMACODE,
        ANTHROPIC,
        OPENAI,
        GOOGLE,
        GOOGLE_VERTEX,
        GITHUB_COPILOT,
        CLAUDE_AGENT,
        AMAZON_BEDROCK,
        AZURE,
        OPENROUTER,
        MISTRAL,
        GITLAB,
    ];
}

// ---------------------------------------------------------------------------
// Event: provider.updated (ephemeral)
// ---------------------------------------------------------------------------

pub const UPDATED_EVENT_TYPE: &str = "provider.updated";

/// The `provider.updated` ephemeral event payload.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Updated {
    /// `Event.ID`, starts with `evt_`.
    pub id: String,
    pub created: f64,
    pub metadata: Option<Vec<(String, JsonValue)>>,
}

/// `Event.Definitions` inventory for this module (`inventory(Updated)`).
pub const EVENT_DEFINITIONS: &[&str] = &[UPDATED_EVENT_TYPE];

// ---------------------------------------------------------------------------
// Scalar schemas
// ---------------------------------------------------------------------------

/// `Provider.Package` - the provider package identifier.
pub type Package = String;

/// `Provider.Activation`: "auto" | "enabled" | "disabled".
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Activation {
    #[default]
    Auto,
    Enabled,
    Disabled,
}

impl Activation {
    pub fn as_str(&self) -> &'static str {
        match self {
            Activation::Auto => "auto",
            Activation::Enabled => "enabled",
            Activation::Disabled => "disabled",
        }
    }

    pub fn parse(value: &str) -> Option<Activation> {
        match value {
            "auto" => Some(Activation::Auto),
            "enabled" => Some(Activation::Enabled),
            "disabled" => Some(Activation::Disabled),
            _ => None,
        }
    }
}

/// `Provider.Compaction` tagged union: `{ type: "summary" } | { type: "native" }`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Compaction {
    #[default]
    Summary,
    Native,
}

impl Compaction {
    pub fn as_str(&self) -> &'static str {
        match self {
            Compaction::Summary => "summary",
            Compaction::Native => "native",
        }
    }
}

/// `Provider.Transport` - "websocket" on a route without a WebSocket channel
/// warns and falls back to HTTP.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Transport {
    #[default]
    Http,
    Websocket,
}

impl Transport {
    pub fn as_str(&self) -> &'static str {
        match self {
            Transport::Http => "http",
            Transport::Websocket => "websocket",
        }
    }
}

/// `Provider.CacheTTL` - prompt-cache lifetime such as "5m", "30m", "1h" or
/// "24h", in models.dev's duration format (`/^\d+(ms|s|m|h|d)$/`).
pub type CacheTTL = String;

/// Validation sketch matching the original `isPattern` check.
pub fn validate_cache_ttl(value: &str) -> Result<(), String> {
    let unit_len = if let Some(stripped) = value.strip_suffix("ms") {
        stripped
    } else if value.ends_with(['s', 'm', 'h', 'd']) {
        &value[..value.len() - 1]
    } else {
        return Err(format!("invalid cache TTL: {value}"));
    };
    if unit_len.is_empty() || !unit_len.chars().all(|c| c.is_ascii_digit()) {
        return Err(format!("invalid cache TTL: {value}"));
    }
    Ok(())
}

/// Keep-alive mode: boolean or structured settings.
#[derive(Debug, Clone, PartialEq)]
pub enum CacheWarming {
    Bool(bool),
    Struct(CacheWarmingSettings),
}

impl Default for CacheWarming {
    fn default() -> Self {
        CacheWarming::Bool(false)
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CacheWarmingSettings {
    /// Duration such as "4 minutes", or "auto" (default) for 90% of the
    /// model's cache.ttl.
    pub interval: Option<String>,
    /// Duration such as "30 minutes".
    pub duration: Option<String>,
}

/// `Provider.Cache` - prompt-cache settings. `ttl` is sent to the provider as
/// given; each provider accepts its own set.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Cache {
    pub ttl: Option<CacheTTL>,
    pub warming: Option<CacheWarming>,
}

/// `Provider.Encoding` - HTTP request body compression; only endpoints known
/// to decode it should enable it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Encoding {
    Zstd,
    Gzip,
    #[default]
    None,
}

impl Encoding {
    pub fn as_str(&self) -> &'static str {
        match self {
            Encoding::Zstd => "zstd",
            Encoding::Gzip => "gzip",
            Encoding::None => "none",
        }
    }
}

/// `Timeout`: finite number of milliseconds, or `false` to disable.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Timeout {
    Millis(f64),
    Disabled,
}

impl Default for Timeout {
    fn default() -> Self {
        Timeout::Millis(0.0)
    }
}

/// `Provider.Tls` - client certificate settings for gateways that require
/// mutual TLS. Values are PEM text; use `{file:...}` to read a file.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tls {
    /// PEM client certificate, usually `{file:/path/to/client.pem}`.
    pub cert: String,
    /// PEM private key, usually `{file:/path/to/client.key}`.
    pub key: String,
    /// Passphrase for an encrypted private key.
    pub passphrase: Option<String>,
}

// ---------------------------------------------------------------------------
// Settings / Request / Info
// ---------------------------------------------------------------------------

/// Opaque JSON value for record-shaped fields (`Schema.Record`, `Schema.Any`).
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

/// `Provider.Settings`. The named fields are the settings the server reads
/// itself; every other key is a provider option for the provider package.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Settings {
    pub timeout: Option<Timeout>,
    pub headerTimeout: Option<Timeout>,
    pub chunkTimeout: Option<Timeout>,
    pub compaction: Option<Compaction>,
    pub cache: Option<Cache>,
    pub transport: Option<Transport>,
    pub encoding: Option<Encoding>,
    pub tls: Option<Tls>,
    /// The `StructWithRest` remainder: arbitrary provider options.
    pub rest: Vec<(String, JsonValue)>,
}

/// `Provider.Overlays` - optional per-provider request overlays.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Overlays {
    pub settings: Option<Settings>,
    pub headers: Option<Vec<(String, String)>>,
    pub body: Option<Vec<(String, JsonValue)>>,
}

/// `Provider.Request` - the fully resolved request overlay. `settings`
/// defaults to empty (`withConstructorDefault(Effect.succeed({}))`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Request {
    pub settings: Settings,
    pub headers: Vec<(String, String)>,
    pub body: Vec<(String, JsonValue)>,
}

/// `Provider.Info`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Info {
    pub id: ID,
    pub canonical: Option<ID>,
    pub integrationID: Option<String>,
    pub name: String,
    pub activation: Activation,
    pub package: Package,
    /// Inherited by every model of this provider; model compatibility
    /// overrides individual fields.
    pub compatibility: Option<ProviderCompatibility>,
    pub overlays: Overlays,
}

/// `ProviderCompatibility` (from `./model-compatibility.js`) - provider-level
/// defaults inherited by its models; model-version features stay model-only.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProviderCompatibility {
    /// OpenAI Chat: assistant-message field that carries reasoning. Unset uses
    /// the streamed field, else `reasoning_content`.
    pub reasoningField: Option<String>,
    /// OpenAI Chat: send the reasoning field on every prior assistant message,
    /// even when empty.
    pub requireReasoning: Option<bool>,
    /// OpenAI Chat: body field for the output token limit. Unset detects it
    /// from the provider.
    pub maxTokensField: Option<String>,
    /// OpenAI Chat: fail a stream that ends without `finish_reason`. Defaults to true.
    pub requireFinishReason: Option<bool>,
    /// OpenAI Chat: insert an assistant message between a tool result and the
    /// next user message.
    pub requireAssistantAfterTool: Option<bool>,
    /// OpenAI Chat, OpenAI Responses and Mistral: whether the endpoint accepts
    /// `prompt_cache_key`.
    pub supportsPromptCacheKey: Option<bool>,
    /// OpenAI Chat: request usage in the stream with `stream_options.include_usage`.
    /// Defaults to true.
    pub streamUsage: Option<bool>,
    /// Prompt-cache marker syntax the endpoint accepts ("anthropic" | "alibaba").
    pub cacheFormat: Option<String>,
    /// System One: where the decision host reads media ("assets" | "state" | "root").
    pub mediaInput: Option<String>,
}

impl Info {
    /// `Info.empty` static - a minimal provider with generated name and
    /// default activation.
    pub fn empty(id: &str) -> Info {
        Info {
            id: id.to_string(),
            canonical: None,
            integrationID: None,
            name: id.to_string(),
            activation: Activation::Auto,
            package: String::new(),
            compatibility: None,
            overlays: Overlays::default(),
        }
    }

    /// Validation sketch for `Provider.Info`.
    pub fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() {
            return Err("provider id must not be empty".to_string());
        }
        if let Some(ttl) = self.overlays.settings.as_ref().and_then(|s| s.cache.as_ref()).and_then(|c| c.ttl.as_ref()) {
            validate_cache_ttl(ttl)?;
        }
        Ok(())
    }
}
