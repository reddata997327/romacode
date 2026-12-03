//! Rust counterpart of the TypeScript module `romacode/packages/sdk/src/index.ts`.
//!
//! Original imports:
//!   export * as Romacode from "./romacode"
//!   export * as Tool from "./tool"
//!   export { ClientError } from "@romacode/client"
//!   export type { RomacodeEvent } from "@romacode/client"
//!   export * from "./contracts"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// ---------------------------------------------------------------------------
// Re-export surface. This mirror keeps the module tree self-contained, so
// the re-exports below name the counterpart modules and define lightweight
// aliases for the types the SDK surface guarantees.
// ---------------------------------------------------------------------------

/// `Romacode` namespace (`./romacode`).
pub mod Romacode {
    pub use super::{ClientError, RomacodeEvent};
}

/// `Tool` namespace (`./tool`).
pub mod Tool {
    pub use super::ToolDescriptor;
}

/// `ClientError` (from `@romacode/client`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClientError {
    pub message: String,
    pub status: Option<u16>,
    pub body: Option<String>,
}

impl std::fmt::Display for ClientError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for ClientError {}

/// `RomacodeEvent` (from `@romacode/client`) - a server event payload:
/// `{ type: string; data: unknown }` at minimum.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RomacodeEvent {
    pub r#type: String,
    pub data: Vec<(String, JsonValue)>,
}

/// `Tool` descriptor re-exported from `./tool`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolDescriptor {
    pub name: String,
    pub description: String,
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
