//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/agent.ts`.
//!
//! Original imports:
//!   export * as Agent from "./agent.js"
//!   import { Schema } from "effect"
//!   import { ephemeral, inventory } from "./event.js"
//!   import { optional } from "./schema.js"
//!   import { Model } from "./model.js"
//!   import { Provider } from "./provider.js"
//!   import { PositiveInt, statics } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// ---------------------------------------------------------------------------
// Branded strings
// ---------------------------------------------------------------------------

/// `Agent.ID`.
pub type ID = String;

/// `Agent.Name`.
pub type Name = String;

/// `Agent.Color`.
pub type Color = String;

/// `Model.Ref` (from `./model.js`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelRef {
    pub id: String,
    pub providerID: String,
    pub variant: Option<String>,
}

/// `Provider.Request` (from `./provider.js`): resolved settings, headers and
/// body overlays.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProviderRequest {
    pub settings: Vec<(String, JsonValue)>,
    pub headers: Vec<(String, String)>,
    pub body: Vec<(String, JsonValue)>,
}

/// Opaque JSON value.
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

// ---------------------------------------------------------------------------
// Info
// ---------------------------------------------------------------------------

/// Agent run mode: "subagent" | "primary" | "all".
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
    Subagent,
    #[default]
    Primary,
    All,
}

impl Mode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Mode::Subagent => "subagent",
            Mode::Primary => "primary",
            Mode::All => "all",
        }
    }

    pub fn parse(value: &str) -> Option<Mode> {
        match value {
            "subagent" => Some(Mode::Subagent),
            "primary" => Some(Mode::Primary),
            "all" => Some(Mode::All),
            _ => None,
        }
    }
}

/// Instructions may be a single string or `{ selected, unselected }` texts.
#[derive(Debug, Clone, PartialEq)]
pub enum Instructions {
    Text(String),
    SelectedUnselected { selected: String, unselected: String },
}

impl Default for Instructions {
    fn default() -> Self {
        Instructions::Text(String::new())
    }
}

/// `Agent.Info`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Info {
    pub id: ID,
    pub name: Name,
    pub model: Option<ModelRef>,
    pub request: ProviderRequest,
    pub system: Option<String>,
    /// Added to the default prompt while the agent is selected, without
    /// replacing it like `system`. A string is introduced as this agent's
    /// instructions, and core tells the model when they stop applying.
    /// `{ selected, unselected }` sends both texts exactly as written:
    /// `selected` while the agent is selected, `unselected` once when the
    /// session switches away.
    pub instructions: Option<Instructions>,
    pub description: Option<String>,
    pub mode: Mode,
    pub hidden: bool,
    pub color: Option<Color>,
    /// `PositiveInt` step limit.
    pub steps: Option<u32>,
}

impl Info {
    /// `Info.default` static - a primary, visible agent with an empty request.
    pub fn default_agent(id: &str) -> Info {
        Info {
            id: id.to_string(),
            name: id.to_string(),
            model: None,
            request: ProviderRequest::default(),
            system: None,
            instructions: None,
            description: None,
            mode: Mode::Primary,
            hidden: false,
            color: None,
            steps: None,
        }
    }

    /// Validation sketch for `Agent.Info`.
    pub fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() {
            return Err("agent id must not be empty".to_string());
        }
        if let Some(steps) = self.steps {
            if steps == 0 {
                return Err("agent steps must be a positive integer".to_string());
            }
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Event: agent.updated (ephemeral)
// ---------------------------------------------------------------------------

pub const UPDATED_EVENT_TYPE: &str = "agent.updated";

/// The `agent.updated` ephemeral event payload.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Updated {
    pub id: String,
    pub created: f64,
    pub metadata: Option<Vec<(String, JsonValue)>>,
}

/// `Event.Definitions` inventory for this module.
pub const EVENT_DEFINITIONS: &[&str] = &[UPDATED_EVENT_TYPE];
