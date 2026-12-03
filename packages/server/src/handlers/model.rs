//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/model.ts`.
//!
// Original imports:
//   import { Model } from "@romacode/core/model"
//   import { Effect } from "effect"
//   import { HttpApiBuilder } from "effect/http-api"
//   import { Api } from "../api"
//   import { response } from "../location"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const MODEL_GROUP_TAG: &str = "server.model";

type Result<T> = std::result::Result<T, String>;

/// The `types` query filter selects which model capabilities to include
/// (e.g. `chat`, `image`, `video`, `embedding`).
pub type ModelTypes = Vec<String>;

/// A model as returned by `Model.Service.available()`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelInfo {
    /// `providerID/modelID` pair, e.g. `anthropic/claude-sonnet-4`.
    pub provider_id: String,
    pub model_id: String,
    pub display_name: String,
    pub context_window: u64,
    pub capabilities: Vec<String>,
}

/// `Model.Service` stand-in.
#[derive(Debug, Clone, Default)]
pub struct ModelServiceStub {
    inner: Vec<ModelInfo>,
    pub default_model: Option<ModelInfo>,
}

impl ModelServiceStub {
    pub fn available(&self, _types: &ModelTypes) -> Vec<ModelInfo> {
        self.inner.clone()
    }
    pub fn default(&self) -> Option<ModelInfo> {
        self.default_model.clone()
    }
}

/// One operation of the group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelOperation {
    pub id: &'static str,
    pub method: &'static str,
    pub path: &'static str,
}

pub static MODEL_OPERATIONS: &[ModelOperation] = &[
    ModelOperation { id: "model.list", method: "GET", path: "/model" },
    ModelOperation { id: "model.default", method: "GET", path: "/model/default" },
];

/// The `server.model` handler group.
#[derive(Debug, Clone, Default)]
pub struct ModelHandler {
    pub models: ModelServiceStub,
}

impl ModelHandler {
    /// `model.list` filtered by capability types.
    pub fn model_list(&self, types: &ModelTypes) -> Result<Vec<ModelInfo>> {
        Ok(self.models.available(types))
    }

    /// `model.default`: the configured default `providerID/modelID`.
    pub fn model_default(&self) -> Result<Option<ModelInfo>> {
        Ok(self.models.default())
    }
}
