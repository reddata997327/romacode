//! Rust counterpart of the TypeScript module `romacode/packages/core/src/app.ts`.
//!
//! Static application identity shared by every request: product name, version
//! and release channel, plus the derived `User-Agent` header value.
//!
//! Original imports:
//!   import { Context, Layer } from "effect"
//!   import { makeGlobalNode } from "@romacode/util/effect/app-node"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Application identity (TypeScript: `Info`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Info {
    pub name: String,
    pub version: String,
    pub channel: String,
}

impl Default for Info {
    fn default() -> Self {
        make(None)
    }
}

/// Builds the identity, filling unset fields with the defaults
/// (TypeScript: `make`).
pub fn make(input: Option<PartialInfo>) -> Info {
    let input = input.unwrap_or_default();
    Info {
        name: input.name.unwrap_or_else(|| "romacode".to_string()),
        version: input.version.unwrap_or_else(|| "unknown".to_string()),
        channel: input.channel.unwrap_or_else(|| "unknown".to_string()),
    }
}

/// Partial identity used to override defaults (TypeScript: `Partial<Info>`).
#[derive(Debug, Clone, Default)]
pub struct PartialInfo {
    pub name: Option<String>,
    pub version: Option<String>,
    pub channel: Option<String>,
}

/// `User-Agent` value derived from the identity (TypeScript: `useragent`).
pub fn useragent(app: &Info) -> String {
    format!("romacode/{}/{}/{}", app.channel, app.version, app.name)
}

/// Global, process-wide identity node (TypeScript: `configured` / `node`).
///
/// The Effect layer is a plain `OnceLock` holding the `Info` value.
pub struct Service {
    info: Info,
}

impl Service {
    /// Boots the global identity with optional overrides
    /// (TypeScript: `layer(input)`).
    pub fn layer(input: Option<PartialInfo>) -> Service {
        Service { info: make(input) }
    }

    pub fn info(&self) -> &Info {
        &self.info
    }
}

impl Default for Service {
    fn default() -> Self {
        Service::layer(None)
    }
}

/// The process-global instance (TypeScript: `node = configured()`).
static NODE: std::sync::OnceLock<Service> = std::sync::OnceLock::new();

pub fn node() -> &'static Service {
    NODE.get_or_init(|| Service::layer(None))
}
