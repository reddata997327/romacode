//! Rust counterpart of the TypeScript module `romacode/packages/client/src/contract.rs`.
//!
//! Original imports:
//!   export { ClientApi, clientNamespace, effectOmitEndpoints, groupNames, promiseOmitEndpoints } from "@romacode/protocol/client"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// ---------------------------------------------------------------------------
// Contract re-exports from `@romacode/protocol/client`. This mirror keeps the
// tree self-contained: each entry re-declares the protocol client surface it
// forwards, with the same names and semantics.
// ---------------------------------------------------------------------------

/// `ClientApi` - the composed client API description.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClientApi {
    pub tag: String,
    pub groups: Vec<ApiGroup>,
}

/// A named route group with its endpoints.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ApiGroup {
    pub id: String,
    pub title: String,
    pub description: String,
    pub endpoints: Vec<Endpoint>,
}

/// One HTTP endpoint.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Endpoint {
    pub id: String,
    pub method: String,
    pub path: String,
    pub summary: String,
}

/// `clientNamespace(endpoint)` - "experimental" when the route path lives
/// under `/api/experimental`.
pub fn clientNamespace(endpoint_path: &str) -> Option<&'static str> {
    if endpoint_path == "/api/experimental" || endpoint_path.starts_with("/api/experimental/") {
        Some("experimental")
    } else {
        None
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

/// `promiseOmitEndpoints` - endpoints omitted from the promise-flavored client.
pub fn promiseOmitEndpoints() -> std::collections::BTreeSet<&'static str> {
    std::collections::BTreeSet::from([
        "pty.connect",
        "persistentPty.connect",
        "mcp.client",
        "machine.link",
        "generate.textLegacy",
    ])
}

/// `effectOmitEndpoints` - endpoints omitted from the effect-flavored client.
pub fn effectOmitEndpoints() -> std::collections::BTreeSet<&'static str> {
    std::collections::BTreeSet::from([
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
