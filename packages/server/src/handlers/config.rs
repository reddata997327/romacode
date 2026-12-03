//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/config.ts`.
//!
// Original imports:
//   import { Config } from "@romacode/core/config"
//   import { ShellSelect } from "@romacode/core/shell/select"
//   import { Effect } from "effect"
//   import { HttpApiBuilder } from "effect/http-api"
//   import { Api } from "../api"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const CONFIG_GROUP_TAG: &str = "server.config";

type Result<T> = std::result::Result<T, HandlerError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandlerError {
    /// `Effect.die` defects surface as internal errors.
    pub message: String,
}

impl HandlerError {
    pub fn defect(message: impl Into<String>) -> Self {
        HandlerError { message: message.into() }
    }
}

/// A config entry as returned by `Config.Service.use((config) => config.entries())`.
#[derive(Debug, Clone, PartialEq)]
pub struct ConfigEntry {
    pub key: String,
    pub value: String,
}

/// Plain-data stand-in for the config service.
#[derive(Debug, Clone, Default)]
pub struct ConfigServiceStub {
    pub entries_inner: Vec<ConfigEntry>,
    /// `config.update` is optional in the service; `None` means unavailable.
    pub update: Option<fn(&str) -> Result<()>>,
}

impl ConfigServiceStub {
    pub fn entries(&self) -> Vec<ConfigEntry> {
        self.entries_inner.clone()
    }
}

/// Shell discovery service stand-in (`ShellSelect.Service.list`).
#[derive(Debug, Clone, Default)]
pub struct ShellSelectServiceStub {
    /// `shell.list` is optional; `None` means discovery is unavailable.
    pub list: Option<fn() -> Vec<String>>,
}

/// The `server.config` handler group. Operations:
/// - `config.get`    -> all config entries
/// - `config.update` -> persist a config change (defects when unavailable)
/// - `config.shells` -> list discoverable shells (defects when unavailable)
#[derive(Debug, Clone, Default)]
pub struct ConfigHandler {
    pub config: ConfigServiceStub,
    pub shell: ShellSelectServiceStub,
}

/// One operation of the group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigOperation {
    pub id: &'static str,
    pub method: &'static str,
    pub path: &'static str,
}

pub static CONFIG_OPERATIONS: &[ConfigOperation] = &[
    ConfigOperation { id: "config.get", method: "GET", path: "/config" },
    ConfigOperation { id: "config.update", method: "PUT", path: "/config" },
    ConfigOperation { id: "config.shells", method: "GET", path: "/config/shells" },
];

impl ConfigHandler {
    /// `config.get`: `Config.Service.use((config) => config.entries())`.
    pub fn config_get(&self) -> Result<Vec<ConfigEntry>> {
        Ok(self.config.entries())
    }

    /// `config.update`: die with a defect when updates are unavailable,
    /// otherwise delegate to the service.
    pub fn config_update(&self, payload: &str) -> Result<()> {
        match self.config.update {
            None => Err(HandlerError::defect("Config updates are unavailable")),
            Some(update) => update(payload),
        }
    }

    /// `config.shells`: die with a defect when shell discovery is unavailable.
    pub fn config_shells(&self) -> Result<Vec<String>> {
        match self.shell.list {
            None => Err(HandlerError::defect("Shell discovery is unavailable")),
            Some(list) => Ok(list()),
        }
    }
}
