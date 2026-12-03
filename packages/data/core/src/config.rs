//! Rust counterpart of the TypeScript module `romacode/packages/data/core/src/config.ts`.
//!
// Original imports:
//   import { Config, ConfigProvider, Effect, Layer, Schema } from "effect"
//   import * as Context from "effect/Context"
//   import { Resource } from "./resource"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// `AppConfigValue`: the deployed stage and its public URL. Both strings must
/// be non-empty (`Schema.NonEmptyString`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AppConfigValue {
    pub stage: String,
    pub publicUrl: String,
}

impl AppConfigValue {
    /// `Schema.decodeUnknownSync(AppConfigValue)`: both fields must be
    /// non-empty.
    pub fn decode(stage: &str, public_url: &str) -> Result<AppConfigValue, String> {
        if stage.is_empty() {
            return Err("stage must be a non-empty string".to_string());
        }
        if public_url.is_empty() {
            return Err("publicUrl must be a non-empty string".to_string());
        }
        Ok(AppConfigValue { stage: stage.to_string(), publicUrl: public_url.to_string() })
    }
}

/// The stage linked at build time (`Resource.App.stage`). Read lazily, so
/// importing this module in a Worker does not touch bindings at module scope;
/// the constant lives in `resource.ts`.
pub fn stage() -> String {
    crate::resource_shim::STAGE.to_string()
}

/// `Config.all({ publicUrl: Config.String("PUBLIC_URL").withDefault("http://localhost:3000") })`
/// mapped over the linked stage.
pub fn config(env: &dyn Fn(&str) -> Option<String>) -> Result<AppConfigValue, String> {
    let public_url = env("PUBLIC_URL").unwrap_or_else(|| "http://localhost:3000".to_string());
    AppConfigValue::decode(&stage(), &public_url)
}

/// `ConfigProvider.fromEnv()` stand-in: read from the process environment.
pub fn fromEnv(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

/// `AppConfig` service (`@romacode/data/AppConfig`) with its layer: parse the
/// config from the environment or die.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AppConfig {
    pub value: AppConfigValue,
}

impl AppConfig {
    /// `AppConfig.layer`: `config.parse(ConfigProvider.fromEnv()).pipe(Effect.orDie)`.
    pub fn layer() -> Result<AppConfig, String> {
        config(&|name| fromEnv(name)).map(|value| AppConfig { value })
    }

    /// The well-known service tag of the context binding.
    pub const SERVICE_TAG: &'static str = "@romacode/data/AppConfig";
}
