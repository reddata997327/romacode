//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/client.ts`.
//!
//! Original imports:
//!   import { LocationNotFoundError, InvalidRequestError, SessionNotFoundError } from "./errors.js"
//!   import { makeDefaultApi } from "./api.js"
//!   import type { Api } from "./api.js"
//!   import type { Context } from "effect"
//!   import { HttpApiMiddleware } from "effect/http-api"
//!   import type { EventGroup } from "./groups/event.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::BTreeSet;

/// `LocationMiddleware` - resolves a request location; fails with
/// `LocationNotFoundError`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LocationMiddleware;

/// `SessionLocationMiddleware` - resolves a session's location; fails with
/// `InvalidRequestError`, `SessionNotFoundError`, or `LocationNotFoundError`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionLocationMiddleware;


/// The composed API description, mirroring the `Api` shape from `./api.js`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Api {
    pub tag: String,
    pub title: String,
    pub version: String,
    pub description: String,
    pub schema_error_middleware: bool,
    pub groups: Vec<ApiGroup>,
}

/// Middleware identities the generated client needs for API typing. The real
/// server uses a form-specific middleware with an undocumented `global`
/// sentinel branch; the client only needs the identity.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClientApi {
    pub api: Api,
    pub location_middleware: LocationMiddleware,
    pub form_location_middleware: SessionLocationMiddleware,
    pub session_location_middleware: SessionLocationMiddleware,
}

/// `ClientApi` - `makeDefaultApi` with client middleware identities.
pub fn client_api() -> ClientApi {
    let mut groups: Vec<ApiGroup> = Vec::new();
    for id in [
        "server.server",
        "server.location",
        "server.agent",
        "server.plugin",
        "server.session",
        "server.event",
        "server.message",
        "server.model",
        "server.generate",
        "server.voice",
        "server.provider",
        "server.integration",
        "server.mcp",
        "server.project",
        "server.form",
        "server.fs",
        "server.command",
        "server.skill",
        "server.rpc",
        "server.pty",
        "server.experimental",
        "server.shell",
        "server.reference",
        "server.worktree",
        "server.vcs",
        "server.debug",
        "server.migration",
        "server.websearch",
        "server.flag",
        "server.config",
    ] {
        groups.push(ApiGroup {
            id: id.to_string(),
            title: id.rsplit('.').next().unwrap_or(id).to_string(),
            description: String::new(),
            endpoints: Vec::new(),
        });
    }
    ClientApi {
        api: Api {
            tag: "server".to_string(),
            title: "romacode HttpApi".to_string(),
            version: "0.0.1".to_string(),
            description: "Experimental HttpApi surface for selected instance routes.".to_string(),
            schema_error_middleware: true,
            groups,
        },
        location_middleware: LocationMiddleware,
        form_location_middleware: SessionLocationMiddleware,
        session_location_middleware: SessionLocationMiddleware,
    }
}

/// `groupNames` - OpenAPI id prefix to client resource name.
pub fn group_names(openapi_prefix: &str) -> Option<&'static str> {
    match openapi_prefix {
        "server.server" => Some("server"),
        "server.debug" => Some("debug"),
        "server.migration" => Some("migration"),
        "server.location" => Some("location"),
        "server.agent" => Some("agent"),
        "server.plugin" => Some("plugin"),
        "server.session" => Some("session"),
        "server.message" => Some("message"),
        "server.model" => Some("model"),
        "server.generate" => Some("generate"),
        "server.voice" => Some("voice"),
        "server.provider" => Some("provider"),
        "server.integration" => Some("integration"),
        "server.websearch" => Some("websearch"),
        "server.flag" => Some("flag"),
        "server.form" => Some("form"),
        "server.fs" => Some("file"),
        "server.command" => Some("command"),
        "server.skill" => Some("skill"),
        "server.rpc" => Some("rpc"),
        "server.event" => Some("event"),
        "server.pty" => Some("pty"),
        "server.experimental" => Some("experimental"),
        "server.shell" => Some("shell"),
        "server.mcp" => Some("mcp"),
        "server.reference" => Some("reference"),
        "server.project" => Some("project"),
        "server.worktree" => Some("worktree"),
        "server.vcs" => Some("vcs"),
        "server.config" => Some("config"),
        _ => None,
    }
}

/// Experimental routes carry no compatibility promise, so the generated
/// clients nest them under `client.experimental` instead of beside stable
/// methods. The URL decides rather than the OpenAPI id, because the URL is
/// what callers depend on and an id can miss its `experimental.` prefix.
pub fn clientNamespace(endpoint_path: &str) -> Option<&'static str> {
    if endpoint_path == "/api/experimental" || endpoint_path.starts_with("/api/experimental/") {
        Some("experimental")
    } else {
        None
    }
}

/// The client paths that shipped before experimental methods moved under
/// `client.experimental`. Each keeps a deprecated alias until the next minor.
/// Frozen: endpoints added since never had another path.
pub fn deprecatedClientPaths() -> BTreeSet<&'static str> {
    BTreeSet::from([
        "config.update",
        "file.unwatch",
        "file.watch",
        "file.write",
        "generate.decisions",
        "generate.image",
        "generate.text",
        "integration.wellknown.add",
        "mcp.add",
        "mcp.client.token",
        "mcp.connect",
        "mcp.disconnect",
        "mcp.remove",
        "migration.v1.status",
        "session.export",
        "session.import",
        "session.instructions.entry.list",
        "session.instructions.entry.put",
        "session.instructions.entry.remove",
        "session.log",
        "session.skill",
        "session.stats",
        "session.wait",
        "voice.models",
        "voice.session",
    ])
}

/// Endpoints omitted from the promise-flavored client.
pub fn promiseOmitEndpoints() -> BTreeSet<&'static str> {
    BTreeSet::from([
        "pty.connect",
        "persistentPty.connect",
        "mcp.client",
        "machine.link",
        "generate.textLegacy",
    ])
}

/// Endpoints omitted from the effect-flavored client.
pub fn effectOmitEndpoints() -> BTreeSet<&'static str> {
    BTreeSet::from([
        "fs.read",
        "fs.write",
        "media.get",
        "artifacts.view",
        "skill.file",
        "pty.connect",
        "persistentPty.connect",
        "mcp.client",
        "machine.link",
        "generate.textLegacy",
    ])
}
