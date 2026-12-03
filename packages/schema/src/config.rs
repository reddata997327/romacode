//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/config.ts`.
//!
//! Original imports:
//!   export * as Config from "./config.js"
//!   import { Schema } from "effect"
//!   import { ephemeral, inventory } from "./event.js"
//!   import { AbsolutePath, optional } from "./schema.js"
//!   import { ConfigAgent } from "./config/agent.js"
//!   import { ConfigMedia } from "./config/media.js"
//!   import { ConfigCompaction } from "./config/compaction.js"
//!   import { ConfigCommand } from "./config/command.js"
//!   import { ConfigExperimental } from "./config/experimental.js"
//!   import { ConfigFormatter } from "./config/formatter.js"
//!   import { ConfigLSP } from "./config/lsp.js"
//!   import { ConfigMCP } from "./config/mcp.js"
//!   import { ConfigModel } from "./config/model.js"
//!   import { ConfigPlugin } from "./config/plugin.js"
//!   import { ConfigProvider } from "./config/provider.js"
//!   import { ConfigReference } from "./config/reference.js"
//!   import { ConfigWebSearch } from "./config/websearch.js"
//!   import { ConfigToolOutput } from "./config/tool-output.js"
//!   import { ConfigWatcher } from "./config/watcher.js"
//!   import { ConfigWarming } from "./config/warming.js"
//!   import { ConfigWorktree } from "./config/worktree.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// ---------------------------------------------------------------------------
// Shared JSON value used for sections whose full shape lives in the
// `config/` submodules (ConfigMedia, ConfigMCP, ...). Each of those is a JSON
// object on the wire; this mirror keeps them opaque but structurally usable.
// ---------------------------------------------------------------------------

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

impl JsonValue {
    pub fn get(&self, key: &str) -> Option<&JsonValue> {
        match self {
            JsonValue::Object(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
}

/// Map representation for `Schema.Record(Schema.String, X)` fields.
pub type Record<T> = Vec<(String, T)>;

// ---------------------------------------------------------------------------
// Info
// ---------------------------------------------------------------------------

/// `update`: "disable" | "notify" | "auto"
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum UpdateMode {
    #[default]
    Disable,
    Notify,
    Auto,
}

impl UpdateMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            UpdateMode::Disable => "disable",
            UpdateMode::Notify => "notify",
            UpdateMode::Auto => "auto",
        }
    }

    pub fn parse(value: &str) -> Option<UpdateMode> {
        match value {
            "disable" => Some(UpdateMode::Disable),
            "notify" => Some(UpdateMode::Notify),
            "auto" => Some(UpdateMode::Auto),
            _ => None,
        }
    }
}

/// `share`: "manual" | "auto" | "disabled"
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ShareMode {
    #[default]
    Manual,
    Auto,
    Disabled,
}

impl ShareMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            ShareMode::Manual => "manual",
            ShareMode::Auto => "auto",
            ShareMode::Disabled => "disabled",
        }
    }

    pub fn parse(value: &str) -> Option<ShareMode> {
        match value {
            "manual" => Some(ShareMode::Manual),
            "auto" => Some(ShareMode::Auto),
            "disabled" => Some(ShareMode::Disabled),
            _ => None,
        }
    }
}

/// Enterprise sharing service configuration.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Enterprise {
    pub url: Option<String>,
}

/// The top-level configuration document, `Config.Info`.
/// Fields typed by the `config/` submodules stay opaque JSON here; their
/// canonical field lists live in the corresponding submodule mirrors.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Info {
    /// JSON schema reference for configuration validation (wire key `$schema`).
    pub dollar_schema: Option<String>,
    /// Default shell to use for terminal and shell tool execution.
    pub shell: Option<String>,
    /// Default model to use when no session or agent model is selected
    /// (`ConfigModel.Selection`, typically `"provider/model"`).
    pub model: Option<String>,
    /// Default primary agent to use when no session agent is selected.
    pub default_agent: Option<String>,
    /// Disable updates, notify when one is available, or install updates automatically.
    pub update: Option<UpdateMode>,
    /// Control whether sessions may be shared manually, automatically, or not at all.
    pub share: Option<ShareMode>,
    /// Enterprise sharing service configuration.
    pub enterprise: Option<Enterprise>,
    /// Username displayed in conversations and used for telemetry identity.
    pub username: Option<String>,
    /// IANA time zone for schedules, e.g. America/Los_Angeles.
    pub timezone: Option<String>,
    /// Run prompts, shell commands or Code Mode actions on a timer, cron schedule,
    /// or push events from connected MCP servers. Defaults to true.
    pub automations: Option<bool>,
    /// Named built-in agent overrides and custom agent definitions
    /// (`ConfigAgent.Info` values).
    pub agents: Option<Record<JsonValue>>,
    /// Enable snapshots used for undo and revert behavior.
    pub snapshots: Option<bool>,
    /// Filesystem watcher configuration (`ConfigWatcher.Info`).
    pub watcher: Option<JsonValue>,
    /// Enable built-in formatters or configure formatter overrides (`ConfigFormatter.Info`).
    pub formatter: Option<JsonValue>,
    /// Enable built-in language servers or configure server overrides (`ConfigLSP.Info`).
    pub lsp: Option<JsonValue>,
    /// Media processing configuration (`ConfigMedia.Info`).
    pub media: Option<JsonValue>,
    /// Tool output truncation thresholds (`ConfigToolOutput.Info`).
    pub tool_output: Option<JsonValue>,
    /// MCP server configuration (`ConfigMCP.Info`).
    pub mcp: Option<JsonValue>,
    /// Conversation compaction behavior (`ConfigCompaction.Info`).
    pub compaction: Option<JsonValue>,
    /// Additional paths or URLs to discover skills from.
    pub skills: Option<Vec<String>>,
    /// Named slash command definitions (`ConfigCommand.Info` values).
    pub commands: Option<Record<JsonValue>>,
    /// Additional paths or URLs supplying ambient instructions.
    pub instructions: Option<Vec<String>>,
    /// Named local directories or Git repositories available as external context
    /// (`ConfigReference.Info`).
    pub references: Option<JsonValue>,
    /// Web search provider selection (`ConfigWebSearch.Selection`).
    pub websearch: Option<JsonValue>,
    /// Ordered plugin enablement directives and external package declarations
    /// (`ConfigPlugin.Plugins`).
    pub plugins: Option<JsonValue>,
    /// Directory defaults for local worktree creation (`ConfigWorktree.Info`).
    pub worktree: Option<JsonValue>,
    /// Keep recently active sessions warm with transient model requests (default: false)
    /// (`ConfigWarming.Warming`).
    pub warming: Option<JsonValue>,
    /// Per-provider overrides keyed by provider ID (`ConfigProvider.Info` values).
    pub providers: Option<Record<JsonValue>>,
    /// Experimental feature flags (`ConfigExperimental.Info`).
    pub experimental: Option<JsonValue>,
}

impl Info {
    /// Validation sketch for `Config.Info`.
    pub fn validate(&self) -> Result<(), String> {
        if let Some(model) = &self.model {
            if !model.contains('/') {
                return Err(format!("invalid model selection: {model}"));
            }
        }
        if let Some(mode) = &self.update {
            let _ = mode.as_str();
        }
        if let Some(mode) = &self.share {
            let _ = mode.as_str();
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Patch
// ---------------------------------------------------------------------------

/// `Config.Patch`: partial configuration update.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Patch {
    /// `Schema.NullOr(Schema.String).pipe(optional)` - None = untouched,
    /// Some(None) = explicit null, Some(Some(x)) = a value.
    pub shell: Option<Option<String>>,
    pub agents: Option<PatchAgents>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PatchAgents {
    pub title: Option<PatchAgentsTitle>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PatchAgentsTitle {
    /// `Schema.NullOr(ConfigModel.Short).pipe(optional)`.
    pub model: Option<Option<String>>,
}

impl Patch {
    pub fn validate(&self) -> Result<(), String> {
        if let Some(Some(model)) = &self.agents.as_ref().and_then(|a| a.title.as_ref()).map(|t| &t.model) {
            if !model.contains('/') && !model.contains('#') {
                return Err(format!("invalid short model: {model}"));
            }
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Entry: Document | Directory
// ---------------------------------------------------------------------------

/// A configuration file discovered on disk.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Document {
    /// Absolute path of the file; `AbsolutePath` in the original.
    pub path: Option<String>,
    pub info: Info,
}

/// A configuration directory whose files are merged.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Directory {
    /// Absolute path of the directory; `AbsolutePath` in the original.
    pub path: String,
}

/// `Config.Entry` discriminated union.
#[derive(Debug, Clone, PartialEq)]
pub enum Entry {
    Document(Document),
    Directory(Directory),
}

impl Entry {
    pub fn kind(&self) -> &'static str {
        match self {
            Entry::Document(_) => "document",
            Entry::Directory(_) => "directory",
        }
    }
}

impl Default for Entry {
    fn default() -> Self {
        Entry::Directory(Directory::default())
    }
}

// ---------------------------------------------------------------------------
// Event: config.updated (ephemeral)
// ---------------------------------------------------------------------------

pub const UPDATED_EVENT_TYPE: &str = "config.updated";

/// The `config.updated` ephemeral event payload.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Updated {
    /// `Event.ID`, starts with `evt_`.
    pub id: String,
    /// Milliseconds since the Unix epoch.
    pub created: f64,
    pub metadata: Option<Record<JsonValue>>,
}

/// `Event.Definitions` inventory for this module.
pub const EVENT_DEFINITIONS: &[&str] = &[UPDATED_EVENT_TYPE];

/// Equivalent of `inventory(Updated)`: returns the module's event definitions.
pub fn event_definitions() -> &'static [&'static str] {
    EVENT_DEFINITIONS
}
