//! Rust counterpart of the TypeScript module `romacode/packages/server/src/routes.ts`.
//!
// Original imports:
//   import { Database } from "@romacode/core/database/database"
//   import { V1Migration } from "@romacode/core/database/v1-migration"
//   import { App } from "@romacode/core/app"
//   import { CodeModeApi } from "@romacode/core/codemode/api"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Node } from "@romacode/util/effect/app-node"
//   import { fetchLayer, httpClient, httpFetch } from "@romacode/util/effect/app-node-platform"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Bus } from "@romacode/core/bus"
//   import { EventLogger } from "@romacode/core/event-logger"
//   import { FileSystemSearch } from "@romacode/core/filesystem/search"
//   import { Config } from "@romacode/core/config"
//   import { BrowserTunnelGateway } from "@romacode/core/experimental/browser-tunnel"
//   import { PtyTicket } from "@romacode/core/pty/ticket"
//   import { PersistentPty } from "@romacode/core/persistent-pty"
//   import { Project } from "@romacode/core/project"
//   import { BlobStore } from "@romacode/core/blob-store"
//   import { VideoGeneration } from "@romacode/core/video-generation"
//   import { Worktree } from "@romacode/core/worktree"
//   import { Session } from "@romacode/core/session"
//   import { Instance } from "@romacode/core/instance/service"
//   import { SessionTransfer } from "@romacode/core/session/transfer"
//   import { InstructionEntry } from "@romacode/core/session/instruction-entry"
//   import { ShellSelect } from "@romacode/core/shell/select"
//   import { Shell } from "@romacode/core/shell"
//   import { Job } from "@romacode/core/job"
//   import { KV } from "@romacode/core/kv"
//   import { Mcp } from "@romacode/core/mcp/index"
//   import { Global } from "@romacode/util/global"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { InstructionDiscovery } from "@romacode/core/instruction-discovery"
//   import { LocationServiceMap } from "@romacode/core/location-service-map"
//   import { LocationActivity } from "@romacode/core/location-activity"
//   import { Identity } from "@romacode/core/machine/identity"
//   import { Machines } from "@romacode/core/machine/machines"
//   import { SessionSearchBuild } from "@romacode/core/session/search-build"
//   import { ModelsDev } from "@romacode/core/models-dev"
//   import { SessionRestart } from "@romacode/core/session/execution/restart"
//   import { Automation } from "@romacode/core/automation"
//   import { PluginUpdate } from "@romacode/core/plugin/update"
//   import { SdkPlugins } from "@romacode/core/plugin/sdk"
//   import { WellKnown } from "@romacode/core/wellknown"
//   import { PushList } from "@romacode/core/push/list"
//   import { PushSender } from "@romacode/core/push/sender"
//   import { PushWatcher } from "@romacode/core/push/watcher"
//   import { Workspace } from "@romacode/core/workspace"
//   import { WorkspaceConnector } from "@romacode/core/environment/workspace-connector"
//   import { Watcher } from "@romacode/core/filesystem/watcher"
//   import { FileWatch } from "@romacode/core/filesystem/file-watch"
//   import { HttpEffect, HttpRouter } from "effect/http"
//   import { HttpApiBuilder } from "effect/http-api"
//   import { Context, Effect, Layer, Option } from "effect"
//   import { Api } from "./api"
//   import { SpaceStore } from "./space-store"
//   import { CorsConfig } from "./cors"
//   import { handlers } from "./handlers"
//   import { MachinesFlag } from "./handlers/machine"
//   import { schemaErrorLayer } from "./middleware/schema-error"
//   import { defectResponseLayer } from "./middleware/defect-response"
//   import { layer } from "./location"
//   import { formLocationLayer } from "./middleware/form-location"
//   import { sessionLocationLayer } from "./middleware/session-location"
//   import { ServerInfo } from "./server-info"
//   import type { EmbeddedRoutesOptions, ServerOptions } from "./options"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// A node of the application service graph, mirroring one entry of the
/// TypeScript `applicationServiceNodes` array.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceNode {
    pub name: &'static str,
    /// Short reason, kept from the comments of the original array.
    pub note: &'static str,
}

pub const APP_NODE: ServiceNode = ServiceNode { name: "App.node", note: "" };
pub const CODEMODE_API_NODE: ServiceNode = ServiceNode { name: "CodeModeApi.node", note: "" };
pub const GLOBAL_NODE: ServiceNode = ServiceNode { name: "Global.node", note: "" };
pub const FS_UTIL_NODE: ServiceNode = ServiceNode { name: "FSUtil.node", note: "" };
pub const DATABASE_NODE: ServiceNode = ServiceNode { name: "Database.node", note: "" };
pub const KV_NODE: ServiceNode = ServiceNode { name: "KV.node", note: "" };
pub const BUS_NODE: ServiceNode = ServiceNode { name: "Bus.node", note: "" };
pub const PERSISTENT_PTY_NODE: ServiceNode = ServiceNode {
    name: "PersistentPty.node",
    // Before the jobs and sessions, so they are released after them: a shutdown's interrupted shell calls and jobs
    // still reach the daemon to stop their commands, and a command being created never falls back to spawning.
    note: "before jobs and sessions",
};
pub const SHELL_DAEMON_NODE: ServiceNode = ServiceNode {
    name: "Shell.daemonNode",
    // Daemon-run shell commands belong to the server, so a Location closing never takes them down.
    note: "daemon-run shell commands belong to the server",
};
pub const EVENT_LOGGER_NODE: ServiceNode = ServiceNode { name: "EventLogger.node", note: "" };
pub const HTTP_CLIENT: ServiceNode = ServiceNode { name: "httpClient", note: "" };
pub const JOB_NODE: ServiceNode = ServiceNode { name: "Job.node", note: "" };
pub const PROJECT_NODE: ServiceNode = ServiceNode { name: "Project.node", note: "" };
pub const PROJECT_SWEEP_NODE: ServiceNode = ServiceNode { name: "Project.sweepNode", note: "" };
pub const WORKTREE_NODE: ServiceNode = ServiceNode { name: "Worktree.node", note: "" };
pub const SESSION_NODE: ServiceNode = ServiceNode { name: "Session.node", note: "" };
pub const INSTANCE_NODE: ServiceNode = ServiceNode { name: "Instance.node", note: "" };
pub const SESSION_TRANSFER_NODE: ServiceNode = ServiceNode { name: "SessionTransfer.node", note: "" };
pub const INSTRUCTION_ENTRY_NODE: ServiceNode = ServiceNode { name: "InstructionEntry.node", note: "" };
pub const SDK_PLUGINS_NODE: ServiceNode = ServiceNode { name: "SdkPlugins.node", note: "" };
pub const PLUGIN_UPDATE_NODE: ServiceNode = ServiceNode { name: "PluginUpdate.node", note: "" };
pub const PTY_TICKET_NODE: ServiceNode = ServiceNode { name: "PtyTicket.node", note: "" };
pub const BROWSER_TUNNEL_GATEWAY_NODE: ServiceNode = ServiceNode { name: "BrowserTunnelGateway.node", note: "" };
pub const WELL_KNOWN_NODE: ServiceNode = ServiceNode { name: "WellKnown.node", note: "" };
pub const SPACE_STORE_NODE: ServiceNode = ServiceNode { name: "SpaceStore.node", note: "" };
pub const LOCATION_SERVICE_MAP_NODE: ServiceNode = ServiceNode { name: "LocationServiceMap.node", note: "" };
pub const LOCATION_ACTIVITY_NODE: ServiceNode = ServiceNode { name: "LocationActivity.node", note: "" };
pub const SESSION_RESTART_NODE: ServiceNode = ServiceNode { name: "SessionRestart.node", note: "" };
pub const AUTOMATION_NODE: ServiceNode = ServiceNode { name: "Automation.node", note: "" };
pub const BLOB_STORE_NODE: ServiceNode = ServiceNode { name: "BlobStore.node", note: "read by the blob route" };
pub const VIDEO_GENERATION_NODE: ServiceNode = ServiceNode {
    name: "VideoGeneration.node",
    // Started with the server, so its leader election and polling resume jobs even before anyone calls the video API.
    note: "started with the server",
};
pub const SESSION_SEARCH_BUILD_NODE: ServiceNode = ServiceNode { name: "SessionSearchBuild.node", note: "" };
pub const WORKSPACE_NODE: ServiceNode = ServiceNode { name: "Workspace.node", note: "" };
pub const MACHINES_NODE: ServiceNode = ServiceNode {
    name: "Machines.node",
    // The machine list: where a carrier hands over the workers dialing in from other computers.
    note: "the machine list",
};
pub const MACHINES_FLAG_NODE: ServiceNode = ServiceNode { name: "MachinesFlag.node", note: "" };
pub const IDENTITY_NODE: ServiceNode = ServiceNode {
    name: "Identity.node",
    // The home's key, which the link's handshake signs with.
    note: "the home's key",
};
pub const FILE_WATCH_NODE: ServiceNode = ServiceNode { name: "FileWatch.node", note: "" };
pub const PUSH_LIST_NODE: ServiceNode = ServiceNode { name: "PushList.node", note: "" };
pub const PUSH_SENDER_NODE: ServiceNode = ServiceNode { name: "PushSender.node", note: "" };
pub const PUSH_WATCHER_NODE: ServiceNode = ServiceNode { name: "PushWatcher.node", note: "" };

/// `applicationServiceNodes` in the original order (the nodes outside this
/// port's coverage are not listed).
pub static APPLICATION_SERVICE_NODES: &[ServiceNode] = &[
    APP_NODE,
    CODEMODE_API_NODE,
    GLOBAL_NODE,
    FS_UTIL_NODE,
    DATABASE_NODE,
    KV_NODE,
    BUS_NODE,
    PERSISTENT_PTY_NODE,
    SHELL_DAEMON_NODE,
    EVENT_LOGGER_NODE,
    HTTP_CLIENT,
    JOB_NODE,
    PROJECT_NODE,
    PROJECT_SWEEP_NODE,
    WORKTREE_NODE,
    SESSION_NODE,
    INSTANCE_NODE,
    SESSION_TRANSFER_NODE,
    INSTRUCTION_ENTRY_NODE,
    SDK_PLUGINS_NODE,
    PLUGIN_UPDATE_NODE,
    PTY_TICKET_NODE,
    BROWSER_TUNNEL_GATEWAY_NODE,
    WELL_KNOWN_NODE,
    SPACE_STORE_NODE,
    LOCATION_SERVICE_MAP_NODE,
    LOCATION_ACTIVITY_NODE,
    SESSION_RESTART_NODE,
    AUTOMATION_NODE,
    BLOB_STORE_NODE,
    VIDEO_GENERATION_NODE,
    SESSION_SEARCH_BUILD_NODE,
    WORKSPACE_NODE,
    MACHINES_NODE,
    MACHINES_FLAG_NODE,
    IDENTITY_NODE,
    FILE_WATCH_NODE,
    PUSH_LIST_NODE,
    PUSH_SENDER_NODE,
    PUSH_WATCHER_NODE,
];

/// `LayerNode.group(applicationServiceNodes)`: group the nodes into one
/// startable application service set.
pub fn application_services() -> Vec<&'static ServiceNode> {
    APPLICATION_SERVICE_NODES.to_vec()
}

/// Server options relevant to route construction (`options.ts` types).
#[derive(Debug, Clone, Default)]
pub struct ServerOptions {
    /// Optional basic password for the listener variant.
    pub password: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct EmbeddedRoutesOptions {
    pub database: Option<String>,
    pub events_persist: Option<bool>,
    pub fs_filewatcher: Option<bool>,
    pub fs_fff: Option<String>,
    pub config_directory: Option<String>,
}

pub type LayerNodeReplacements = Vec<String>;

/// `createRoutes(options = {}, serviceURLs = () => [], overrides = [])`
pub fn createRoutes(
    options: Option<ServerOptions>,
    serviceURLs: fn() -> Vec<String>,
    overrides: LayerNodeReplacements,
) -> RoutesBuilder {
    let options = options.unwrap_or_default();
    makeRoutes(
        options.password.clone(),
        EmbeddedRoutesOptions {
            config_directory: None,
            ..Default::default()
        },
        serviceURLs,
        overrides,
    )
}

/// The routes without a listener: no password gate, so the embedder owns access
/// to the API surface. A per-session `Instance` provider goes in `overrides`
/// as `Instance.node.replace(...)`.
pub fn createEmbeddedRoutes(
    options: Option<EmbeddedRoutesOptions>,
    overrides: LayerNodeReplacements,
) -> RoutesBuilder {
    makeRoutes(None, options.unwrap_or_default(), || Vec::new(), overrides)
}

/// Runtime replacements applied after the standard set, so later entries win.
#[derive(Debug, Clone, Default)]
pub struct StandardReplacements {
    pub entries: Vec<(&'static str, String)>,
}

impl StandardReplacements {
    fn push(&mut self, name: &'static str, value: String) {
        self.entries.push((name, value));
    }
}

/// The `standard` replacement list of `makeRoutes`, describing which service
/// nodes are swapped for configured versions.
pub fn standard_replacements(options: &EmbeddedRoutesOptions) -> StandardReplacements {
    let mut r = StandardReplacements::default();
    r.push("CodeModeApi.node", "in-process fetch target: this router".to_string());
    r.push("Database.node", format!("Database.configured({:?})", options.database));
    r.push("WorkspaceConnector.node", "Workspace.connectorNode".to_string());
    r.push("Bus.node", format!("Bus.configured({{ persist: {:?} }})", options.events_persist));
    r.push("ModelsDev.node", "ModelsDev.configured(options.models)".to_string());
    r.push("httpFetch", "fetchLayer(options.fetch)".to_string());
    r.push("Watcher.node", format!("Watcher.configured({{ enabled: {:?} }})", options.fs_filewatcher));
    r.push("FileWatch.node", format!("FileWatch.configured({{ enabled: {:?} }})", options.fs_filewatcher));
    r.push("FileSystemSearch.node", format!("FileSystemSearch.configured({{ fff: {:?} }})", options.fs_fff));
    r.push(
        "Global.node",
        match &options.config_directory {
            Some(dir) => format!("Global.layerWith({{ config: {:?} }})", dir),
            None => "Global.layerWith({})".to_string(),
        },
    );
    r.push("Config.node", "Config.configured(options.config)".to_string());
    r.push("InstructionDiscovery.node", "InstructionDiscovery.configured(options.instructions)".to_string());
    r.push("ShellSelect.node", "ShellSelect.configured(options.windows)".to_string());
    r.push(
        "Mcp.node",
        "Mcp.configured({ clientInfo: { name: \"romacode\", version: options.app?.version ?? \"unknown\" } })".to_string(),
    );
    r
}

/// A route table: `method + path -> operation id`. The original builds an
/// `effect` `HttpApiBuilder.layer(Api, { openapiPath: "/openapi.json" })` from
/// the merged handler groups; here the shape is data, not code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteEntry {
    pub method: &'static str,
    pub path: &'static str,
    /// The `HttpApiGroup` operation id (e.g. `session.prompt`).
    pub handler: &'static str,
    /// True when the route responds with an SSE/text-event-stream body.
    pub sse: bool,
}

/// Representative top-level routes assembled from the handler groups.
pub static ROUTE_TABLE: &[RouteEntry] = &[
    RouteEntry { method: "GET", path: "/session", handler: "session.list", sse: false },
    RouteEntry { method: "POST", path: "/session", handler: "session.create", sse: false },
    RouteEntry { method: "GET", path: "/session/{sessionID}", handler: "session.get", sse: false },
    RouteEntry { method: "POST", path: "/session/{sessionID}/prompt", handler: "session.prompt", sse: false },
    RouteEntry { method: "POST", path: "/session/{sessionID}/command", handler: "session.command", sse: false },
    RouteEntry { method: "GET", path: "/session/{sessionID}/message/{messageID}", handler: "session.message", sse: false },
    RouteEntry { method: "GET", path: "/event", handler: "event.subscribe", sse: true },
    RouteEntry { method: "GET", path: "/config", handler: "config.get", sse: false },
    RouteEntry { method: "GET", path: "/command", handler: "command.list", sse: false },
    RouteEntry { method: "GET", path: "/provider", handler: "provider.list", sse: false },
    RouteEntry { method: "GET", path: "/model", handler: "model.list", sse: false },
    RouteEntry { method: "GET", path: "/fs", handler: "fs.list", sse: false },
    RouteEntry { method: "GET", path: "/fs/find", handler: "fs.find", sse: false },
    RouteEntry { method: "GET", path: "/fs/file", handler: "fs.read", sse: false },
    RouteEntry { method: "PUT", path: "/fs/file", handler: "fs.write", sse: false },
];

/// Minimal JSON-schema slice for the openapi vendor conversion below (the
/// `$ref` branch of the vendor's `convertToOpenAPISchema` that renders
/// `/openapi.json`).
#[derive(Debug, Clone, Default, PartialEq)]
struct JsonSchemaRef {
    /// `$ref` when the schema is a reference.
    ref_: Option<String>,
    /// Remaining schema fields beside `$ref`/`$defs`, in document order as
    /// `(name, json)` pairs.
    rest: Vec<(String, String)>,
}

// vendored from @standard-community/standard-openapi@0.2.9 patch
/// Patched `convertToOpenAPISchema` ref branch: a `$ref` containing `://`
/// points outside the generated document (a vendor URL that cannot be
/// rewritten to `#/components/schemas/...`), so the ref and `$defs` are
/// dropped - the schema keeps its remaining fields, degrading to
/// `{"type": "string"}` when the ref was bare. Local refs keep the original
/// behavior: the last path segment names the component and the ref is
/// rewritten to `#/components/schemas/{id}` (component registration side
/// effects are not modeled here).
fn convertToOpenAPISchemaRef(schema: &JsonSchemaRef) -> JsonSchemaRef {
    if let Some(reference) = schema.ref_.as_deref() {
        if reference.contains("://") {
            if schema.rest.is_empty() {
                return JsonSchemaRef {
                    ref_: None,
                    rest: vec![("type".to_string(), "string".to_string())],
                };
            }
            return JsonSchemaRef {
                ref_: None,
                rest: schema.rest.clone(),
            };
        }
        let id = reference.rsplit('/').next().unwrap_or_default();
        return JsonSchemaRef {
            ref_: Some(format!("#/components/schemas/{id}")),
            rest: schema.rest.clone(),
        };
    }
    schema.clone()
}

/// Result of `makeRoutes`: the API layer plus the first-run migration layer.
pub struct RoutesBuilder {
    pub openapi_path: &'static str,
    pub routes: Vec<RouteEntry>,
    /// Router config from the original: MCP server names are path parameters and
    /// clients name servers longer than find-my-way's default 100 characters.
    pub max_param_length: usize,
    /// `V1Migration.layer` merged next to the API layer.
    pub v1_migration: bool,
}

fn makeRoutes(
    password: Option<String>,
    options: EmbeddedRoutesOptions,
    serviceURLs: fn() -> Vec<String>,
    overrides: LayerNodeReplacements,
) -> RoutesBuilder {
    let _ = (password, options, serviceURLs, overrides);
    RoutesBuilder {
        openapi_path: "/openapi.json",
        routes: ROUTE_TABLE.to_vec(),
        max_param_length: 512,
        v1_migration: true,
    }
}
