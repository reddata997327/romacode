//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/provider.ts`.
//!
// Original imports:
//   import { Provider } from "@romacode/core/provider"
//   import { ProviderNotFoundError } from "@romacode/protocol/errors"
//   import { Effect } from "effect"
//   import { HttpApiBuilder } from "effect/http-api"
//   import { Api } from "../api"
//   import { response } from "../location"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const PROVIDER_GROUP_TAG: &str = "server.provider";

type Result<T> = std::result::Result<T, ProtocolError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtocolError {
    pub code: &'static str,
    pub provider_id: Option<String>,
    pub message: String,
}

/// A provider as returned by `Provider.Service.available()` / `.get()`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderInfo {
    /// Provider id, e.g. `anthropic`, `openai`, `google`.
    pub id: String,
    pub name: String,
    /// models.dev catalog id backing this provider.
    pub source: String,
    pub models: Vec<String>,
}

/// `Provider.Service` stand-in.
#[derive(Debug, Clone, Default)]
pub struct ProviderServiceStub {
    inner: Vec<ProviderInfo>,
}

impl ProviderServiceStub {
    pub fn available(&self) -> Vec<ProviderInfo> {
        self.inner.clone()
    }
    pub fn get(&self, provider_id: &str) -> Option<ProviderInfo> {
        self.inner.iter().find(|p| p.id == provider_id).cloned()
    }
}

/// One operation of the group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderOperation {
    pub id: &'static str,
    pub method: &'static str,
    pub path: &'static str,
}

pub static PROVIDER_OPERATIONS: &[ProviderOperation] = &[
    ProviderOperation { id: "provider.list", method: "GET", path: "/provider" },
    ProviderOperation { id: "provider.get", method: "GET", path: "/provider/{providerID}" },
];

/// The `server.provider` handler group.
#[derive(Debug, Clone, Default)]
pub struct ProviderHandler {
    pub providers: ProviderServiceStub,
}

impl ProviderHandler {
    /// `provider.list`: every available provider.
    pub fn provider_list(&self) -> Result<Vec<ProviderInfo>> {
        Ok(self.providers.available())
    }

    /// `provider.get`: 404-shaped `ProviderNotFoundError` when missing.
    pub fn provider_get(&self, provider_id: &str) -> Result<ProviderInfo> {
        match self.providers.get(provider_id) {
            Some(provider) => Ok(provider),
            None => Err(ProtocolError {
                code: "ProviderNotFoundError",
                provider_id: Some(provider_id.to_string()),
                message: format!("Provider not found: {provider_id}"),
            }),
        }
    }
}
