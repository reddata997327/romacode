//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/groups/config.rs`.
//!
//! Original imports:
//!   import { Config } from "@romacode/schema/config"
//!   import { ConfigShell } from "@romacode/schema/config/shell"
//!   import { Schema } from "effect"
//!   import { HttpApiEndpoint, HttpApiGroup, HttpApiSchema, OpenApi } from "effect/http-api"
//!   import { LocationQuery, locationQueryOpenApi } from "./location.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// `LocationQuery.fields` stand-in: the shared location selector query.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LocationQuery {
    /// Absolute directory of the requested location.
    pub directory: String,
    /// Optional workspace selector.
    pub workspaceID: Option<String>,
}

/// `ConfigShell.Option` stand-in (from `@romacode/schema/config/shell`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConfigShellOption {
    pub name: String,
    pub path: String,
}

/// One HTTP endpoint inside a group (shared shape with the api.rs mirror).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Endpoint {
    pub id: String,
    pub method: String,
    pub path: String,
    pub summary: String,
    pub description: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ApiGroup {
    pub id: String,
    pub title: String,
    pub description: String,
    pub endpoints: Vec<Endpoint>,
}

/// `ConfigGroup` - `server.config`: location-scoped configuration routes.
///
/// Endpoints:
/// - `config.get` - `GET /api/config`: return configuration documents and
///   discovery sources for the requested location, from lowest to highest
///   priority.
/// - `config.shells` - `GET /api/config/shell`: return shells available to
///   terminal and agent execution.
/// - `config.update` - `PATCH /api/experimental/config`: patch supported
///   fields in the highest-precedence global configuration document.
///   Experimental: may change without compatibility guarantees.
pub fn ConfigGroup() -> ApiGroup {
    ApiGroup {
        id: "server.config".to_string(),
        title: "config".to_string(),
        description: "Location-scoped configuration routes.".to_string(),
        endpoints: vec![
            Endpoint {
                id: "config.get".to_string(),
                method: "GET".to_string(),
                path: "/api/config".to_string(),
                summary: "Get configuration".to_string(),
                description: "Return configuration documents and discovery sources for the requested location, from lowest to highest priority.".to_string(),
            },
            Endpoint {
                id: "config.shells".to_string(),
                method: "GET".to_string(),
                path: "/api/config/shell".to_string(),
                summary: "List available shells".to_string(),
                description: "Return shells available to terminal and agent execution.".to_string(),
            },
            Endpoint {
                id: "experimental.config.update".to_string(),
                method: "PATCH".to_string(),
                path: "/api/experimental/config".to_string(),
                summary: "Update global configuration".to_string(),
                description: "Patch supported fields in the highest-precedence global configuration document.".to_string(),
            },
        ],
    }
}
