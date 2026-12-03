//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/command.ts`.
//!
//! Original imports:
//!   export * as Command from "./command.js"
//!   import { Schema } from "effect"
//!   import { ephemeral, inventory } from "./event.js"
//!   import { optional } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// ---------------------------------------------------------------------------
// Info
// ---------------------------------------------------------------------------

/// `Command.Info` - a named slash command definition.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Info {
    pub name: String,
    pub description: Option<String>,
}

impl Info {
    /// Validation sketch for `Command.Info`.
    pub fn validate(&self) -> Result<(), String> {
        if self.name.is_empty() {
            return Err("command name must not be empty".to_string());
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Event: command.updated (ephemeral)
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

pub const UPDATED_EVENT_TYPE: &str = "command.updated";

/// The `command.updated` ephemeral event payload.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Updated {
    /// `Event.ID`, starts with `evt_`.
    pub id: String,
    /// Milliseconds since the Unix epoch.
    pub created: f64,
    pub metadata: Option<Vec<(String, JsonValue)>>,
}

/// `Event.Definitions` inventory for this module.
pub const EVENT_DEFINITIONS: &[&str] = &[UPDATED_EVENT_TYPE];
