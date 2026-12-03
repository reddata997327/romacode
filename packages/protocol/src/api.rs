//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/api.ts`.
//!
//! Original imports:
//!   import { Context } from "effect"
//!   import { HttpApi, HttpApiGroup, HttpApiMiddleware, OpenApi } from "effect/http-api"
//!   import { SchemaErrorMiddleware } from "./middleware/schema-error.js"
//!   import { GenerateGroup } from "./groups/generate.js"
//!   import { ExperimentalGroup } from "./groups/experimental.js"
//!   import { VoiceGroup } from "./groups/voice.js"
//!   import { MessageGroup } from "./groups/message.js"
//!   import { ModelGroup } from "./groups/model.js"
//!   import { ProviderGroup } from "./groups/provider.js"
//!   import { makeSessionGroup } from "./groups/session.js"
//!   import { FileSystemGroup } from "./groups/fs.js"
//!   import { makeFormGroup } from "./groups/form.js"
//!   import { CommandGroup } from "./groups/command.js"
//!   import { SkillGroup } from "./groups/skill.js"
//!   import { RpcGroup } from "./groups/rpc.js"
//!   import { EventGroup, makeEventGroup } from "./groups/event.js"
//!   import type { Definition } from "@romacode/schema/event"
//!   import { AgentGroup } from "./groups/agent.js"
//!   import { PluginGroup } from "./groups/plugin.js"
//!   import { ServerGroup } from "./groups/server.js"
//!   import { DebugGroup } from "./groups/debug.js"
//!   import { makePtyGroup } from "./groups/pty.js"
//!   import { ShellGroup } from "./groups/shell.js"
//!   import { ReferenceGroup } from "./groups/reference.js"
//!   import { makeLocationGroup } from "./groups/location.js"
//!   import { IntegrationGroup } from "./groups/integration.js"
//!   import { WebSearchGroup } from "./groups/websearch.js"
//!   import { FlagGroup } from "./groups/flag.js"
//!   import { makeMcpGroup } from "./groups/mcp.js"
//!   import { ProjectGroup } from "./groups/project.js"
//!   import { WorktreeGroup } from "./groups/worktree.js"
//!   import { VcsGroup } from "./groups/vcs.js"
//!   import { MigrationGroup } from "./groups/migration.js"
//!   import { ConfigGroup } from "./groups/config.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// ---------------------------------------------------------------------------
// Api description model
// ---------------------------------------------------------------------------

/// One HTTP endpoint inside a group.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Endpoint {
    /// Endpoint id, e.g. `"session.list"`.
    pub id: String,
    /// HTTP verb.
    pub method: HttpMethod,
    /// Route path with `:param` placeholders.
    pub path: String,
    pub summary: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum HttpMethod {
    #[default]
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

impl HttpMethod {
    pub fn as_str(&self) -> &'static str {
        match self {
            HttpMethod::Get => "GET",
            HttpMethod::Post => "POST",
            HttpMethod::Put => "PUT",
            HttpMethod::Patch => "PATCH",
            HttpMethod::Delete => "DELETE",
        }
    }
}

/// A named route group, `HttpApiGroup.make(id)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ApiGroup {
    /// Group id, e.g. `"server.session"`.
    pub id: String,
    pub title: String,
    pub description: String,
    pub endpoints: Vec<Endpoint>,
}

/// The composed `HttpApi<"server", ...>` description. Middleware placement is
/// protocol-owned; the server injects concrete keys so core service
/// identities stay downstream.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Api {
    /// Always `"server"` (the `HttpApi.make("server")` tag).
    pub tag: String,
    pub title: String,
    pub version: String,
    pub description: String,
    /// `SchemaErrorMiddleware` is applied last, after group composition.
    pub schema_error_middleware: bool,
    pub groups: Vec<ApiGroup>,
}

const OPENAPI_TITLE: &str = "romacode HttpApi";
const OPENAPI_VERSION: &str = "0.0.1";
const OPENAPI_DESCRIPTION: &str = "Experimental HttpApi surface for selected instance routes.";

/// `makeApiFromGroup(eventGroup, ...)` - compose the full API, in declaration
/// order, with the event group provided by the caller.
pub fn make_api_from_group(event_group: ApiGroup, location_group: Option<ApiGroup>) -> Api {
    let mut groups: Vec<ApiGroup> = Vec::new();
    let mut add = |id: &str, endpoints: Vec<Endpoint>| {
        groups.push(ApiGroup {
            id: id.to_string(),
            title: id.rsplit('.').next().unwrap_or(id).to_string(),
            description: String::new(),
            endpoints,
        });
    };
    let empty = Vec::new;
    add("server.server", empty());
    if let Some(location) = location_group {
        groups.push(location);
    }
    add("server.agent", empty());
    add("server.plugin", empty());
    add("server.session", empty());
    groups.push(event_group.clone());
    add("server.message", empty());
    add("server.model", empty());
    add("server.generate", empty());
    add("server.voice", empty());
    add("server.provider", empty());
    add("server.integration", empty());
    add("server.mcp", empty());
    add("server.project", empty());
    add("server.form", empty());
    add("server.fs", empty());
    add("server.command", empty());
    add("server.skill", empty());
    add("server.rpc", empty());
    groups.push(event_group);
    add("server.pty", empty());
    add("server.experimental", empty());
    add("server.shell", empty());
    add("server.reference", empty());
    add("server.worktree", empty());
    add("server.vcs", empty());
    add("server.debug", empty());
    add("server.migration", empty());
    add("server.websearch", empty());
    add("server.flag", empty());
    add("server.config", empty());
    Api {
        tag: "server".to_string(),
        title: OPENAPI_TITLE.to_string(),
        version: OPENAPI_VERSION.to_string(),
        description: OPENAPI_DESCRIPTION.to_string(),
        schema_error_middleware: true,
        groups,
    }
}

/// `makeApi(options)` - build the API with a caller-provided event
/// definition set (the `EventGroupFor<Definitions>` parameter).
pub fn make_api(event_group: ApiGroup, location_group: Option<ApiGroup>) -> Api {
    make_api_from_group(event_group, location_group)
}

/// `makeDefaultApi(options)` - build the API with the default
/// `EventGroup` (definitions from `EventManifest.ServerDefinitions`).
pub fn make_default_api(location_group: Option<ApiGroup>) -> Api {
    make_api_from_group(crate::api::default_event_group(), location_group)
}

/// Stand-in for the default `EventGroup` route set.
pub fn default_event_group() -> ApiGroup {
    ApiGroup {
        id: "server.event".to_string(),
        title: "event".to_string(),
        description: "Experimental event stream routes.".to_string(),
        endpoints: vec![Endpoint {
            id: "event.subscribe".to_string(),
            method: HttpMethod::Get,
            path: "/api/event".to_string(),
            summary: "Subscribe to events".to_string(),
        }],
    }
}
