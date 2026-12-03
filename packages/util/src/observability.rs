//! Rust counterpart of the TypeScript module `romacode/packages/util/src/observability.ts`.
//!
//! Original imports:
//!   export * as Observability from "./observability.js"
//!   import { filesystem } from "./effect/app-node-platform.js"
//!   import { LayerNode } from "./effect/layer-node.js"
//!   import { Layer, Logger, References, Schema } from "effect"
//!   import { FetchHttpClient } from "effect/http"
//!   import { OtlpExporter, OtlpSerialization } from "effect/observability"
//!   import { Logging } from "./observability/logging.js"
//!   import { Otlp } from "./observability/otlp.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::env;

/// `Observability.Options` - exporter configuration.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Options {
    pub endpoint: Option<String>,
    /// Raw `key=value` header pairs.
    pub headers: Option<String>,
    pub client: Option<String>,
    pub version: Option<String>,
    pub channel: Option<String>,
}

impl Options {
    /// Defaults read from the OpenTelemetry exporter environment, matching
    /// the original call-site default.
    pub fn from_env() -> Options {
        Options {
            endpoint: env::var("OTEL_EXPORTER_OTLP_ENDPOINT").ok(),
            headers: env::var("OTEL_EXPORTER_OTLP_HEADERS").ok(),
            client: None,
            version: None,
            channel: None,
        }
    }
}

/// The resolved app identity passed to loggers and exporters.
#[derive(Debug, Clone, PartialEq)]
pub struct App {
    pub client: String,
    pub version: String,
    pub channel: String,
}

/// Which logger stack the resolved layer selects.
#[derive(Debug, Clone, PartialEq)]
pub enum LayerKind {
    /// Local loggers only; no OTLP endpoint configured.
    Local,
    /// Local loggers plus OTLP log exporters and the tracing layer.
    Otlp,
}

/// The resolved observability stack. The original returns composed Effect
/// layers; this mirror returns the same decision with its inputs so callers
/// can wire sinks.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedLayer {
    pub kind: LayerKind,
    pub app: App,
    pub options: Options,
    /// `References.MinimumLogLevel` equivalent.
    pub minimum_log_level: String,
}

/// `Observability.layer(options)` - build the logger/tracing stack. With no
/// endpoint configured only the local file loggers are installed; otherwise
/// the OTLP exporters are merged in and fall back to local on failure
/// (`Layer.catchCause(() => local)`).
pub fn layer(options: Options) -> ResolvedLayer {
    let app = App {
        client: options.client.clone().unwrap_or_else(|| "romacode".to_string()),
        version: options.version.clone().unwrap_or_else(|| "unknown".to_string()),
        channel: options.channel.clone().unwrap_or_else(|| "local".to_string()),
    };
    let kind = if options.endpoint.as_deref().map(|e| !e.is_empty()).unwrap_or(false) {
        LayerKind::Otlp
    } else {
        LayerKind::Local
    };
    ResolvedLayer {
        kind,
        app,
        options,
        minimum_log_level: minimum_log_level(),
    }
}

/// The default layer: `Layer.suspend(() => layer())` - constructing loggers
/// eagerly at module scope performs I/O (file logger, run id) that workerd
/// forbids in global scope, so construction stays lazy.
pub fn layer_default() -> ResolvedLayer {
    layer(Options::from_env())
}

/// `Logging.minimumLogLevel()` from `./observability/logging.js`, inlined:
/// derive the threshold from `OTEL_LEVEL`-style env overrides.
fn minimum_log_level() -> String {
    env::var("ROMACODE_LOG_LEVEL")
        .or_else(|_| env::var("ROMACODE_LOG_LEVEL"))
        .unwrap_or_else(|_| "info".to_string())
}
