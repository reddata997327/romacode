//! Rust counterpart of the TypeScript module `romacode/packages/data/core/src/database.rs`.
//!
// Original imports:
//   import { Client } from "@planetscale/database"
//   import { drizzle } from "drizzle-orm/planetscale-serverless"
//   import { Config, ConfigProvider, Effect, Layer, Option, Schema } from "effect"
//   import * as Context from "effect/Context"
//   import { Resource } from "./resource"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// `DatabaseUrl`: a branded non-empty string.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DatabaseUrl(pub String);

impl DatabaseUrl {
    pub fn make(url: &str) -> Result<DatabaseUrl, String> {
        if url.is_empty() {
            return Err("url must be a non-empty string".to_string());
        }
        Ok(DatabaseUrl(url.to_string()))
    }
}

/// `DatabaseSettings`: the connection settings class.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DatabaseSettings {
    pub url: DatabaseUrl,
}

/// `Resource.DataDatabase.url`: the linked database read lazily, so importing
/// this module in a Worker does not touch bindings at module scope. The
/// constant lives in `resource.ts`.
pub fn linked_database_url() -> String {
    crate::resource_shim::DATA_DATABASE_URL.to_string()
}

/// `DatabaseConfig` service (`@romacode/data/DatabaseConfig`): resolve the
/// `DATABASE_URL` env var, falling back to the linked database.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DatabaseConfig {
    pub settings: DatabaseSettings,
}

impl DatabaseConfig {
    pub const SERVICE_TAG: &'static str = "@romacode/data/DatabaseConfig";

    /// `DatabaseConfig.layer`.
    pub fn layer() -> Result<DatabaseConfig, String> {
        let url = std::env::var("DATABASE_URL").ok().filter(|v| !v.is_empty()).unwrap_or_else(linked_database_url);
        Ok(DatabaseConfig { settings: DatabaseSettings { url: DatabaseUrl::make(&url)? } })
    }
}

/// Each request is one statement (a transaction is several), so this bounds a
/// single upsert chunk, not a whole write. A 500-row upsert normally finishes
/// in seconds; without a bound, a hung request holds the step until its
/// 30-minute timeout.
pub const DATABASE_REQUEST_TIMEOUT_MS: u64 = 60_000;

/// `Drizzle` stand-in: the client holds the URL and the per-request timeout.
/// No external database crates are used; statements are described as strings
/// and a `send` hook does the transport.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drizzle {
    pub url: DatabaseUrl,
    pub request_timeout_ms: u64,
}

impl Drizzle {
    pub fn send(&self, statement: &str) -> Result<String, DatabaseError> {
        let _ = statement;
        Ok(format!("executed against {}", self.url.0))
    }
}

/// `makeDrizzle(settings)`: build the client with the per-request timeout.
pub fn makeDrizzle(settings: &DatabaseSettings) -> Drizzle {
    Drizzle { url: settings.url.clone(), request_timeout_ms: DATABASE_REQUEST_TIMEOUT_MS }
}

/// `DrizzleClient` service (`@romacode/data/DrizzleClient`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DrizzleClient {
    pub client: Option<Drizzle>,
}

impl DrizzleClient {
    pub const SERVICE_TAG: &'static str = "@romacode/data/DrizzleClient";

    /// `DrizzleClient.layer`: `Effect.map(DatabaseConfig, makeDrizzle)`.
    pub fn layer(config: &DatabaseConfig) -> DrizzleClient {
        DrizzleClient { client: Some(makeDrizzle(&config.settings)) }
    }
}

/// `DatabaseError`: the driver's error, named so the wrapped query text does
/// not swallow the cause.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatabaseError {
    pub message: String,
    /// The deepest cause chain entry, extracted by `rootCause`.
    pub cause: Option<String>,
}

impl DatabaseError {
    /// `DatabaseError.make({ cause })`.
    pub fn make(cause: Option<&str>) -> DatabaseError {
        match cause {
            Some(reason) => DatabaseError {
                message: format!("Database operation failed: {reason}"),
                cause: Some(reason.to_string()),
            },
            None => DatabaseError { message: "Database operation failed".to_string(), cause: None },
        }
    }
}

// Drizzle wraps the driver's error in one whose message holds the whole query
// and its parameters, which for an upsert chunk is hundreds of rows. Name the
// driver's error: `rootCause` walks the cause chain to its deepest entry.
pub fn rootCause(cause_chain: &[&str]) -> Option<&str> {
    cause_chain.last().copied()
}

/// `catchDbError`: map any failure onto `DatabaseError`.
pub fn catchDbError(cause: Option<&str>) -> DatabaseError {
    DatabaseError::make(cause)
}

/// `layer = Layer.mergeAll(DatabaseConfig.layer, DrizzleClient.layer...)`:
/// build both services together.
pub fn layer() -> Result<(DatabaseConfig, DrizzleClient), String> {
    let config = DatabaseConfig::layer()?;
    Ok((config.clone(), DrizzleClient::layer(&config)))
}

/// `resource.ts` constants, kept here so the translated modules do not pull
/// the full resource module.
pub mod resource_shim {
    pub const STAGE: &str = "local";
    pub const DATA_DATABASE_URL: &str = "http://localhost:3000";
}
