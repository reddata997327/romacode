//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/effect/plugin.ts`.
//!
// Original imports:
//   import type { ExperimentalApi, ExperimentalGenerateApi, PluginApi } from "@romacode/client/effect/api"
//   import type { Location } from "@romacode/schema/location"
//   import type { Effect, Scope } from "effect"
//   import type { PluginOptions } from "../options.js"
//   import type { App } from "../app.js"
//   import type { AgentDomain } from "./agent.js"
//   import type { ExperimentalArtifactDomain } from "./artifact.js"
//   import type { AISDKDomain } from "./aisdk.js"
//   import type { CommandDomain } from "./command.js"
//   import type { EventDomain } from "./event.js"
//   import type { IntegrationDomain } from "./integration.js"
//   import type { MCPDomain } from "./mcp.js"
//   import type { ModelDomain } from "./model.js"
//   import type { ProviderDomain } from "./provider.js"
//   import type { ExperimentalPushDomain } from "./push.js"
//   import type { ReferenceDomain } from "./reference.js"
//   import type { RpcDomain } from "./rpc.js"
//   import type { SessionDomain } from "./session.js"
//   import type { ShellDomain } from "./shell.js"
//   import type { SkillDomain } from "./skill.js"
//   import type { StorageDomain } from "./storage.js"
//   import type { ToolDomain } from "./tool.js"
//   import type { VcsDomain } from "./vcs.js"
//   import type { WebSearchDomain } from "./websearch.js"
//   import type { WorktreeDomain } from "./worktree.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Plugin options from `../options.ts`.
pub type PluginOptions = Vec<(String, String)>;

/// App info from `../app.ts`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct App {
    pub version: Option<String>,
}

/// `Location.Info` from the schema package.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LocationInfo {
    pub directory: String,
    pub workspace_id: Option<String>,
}

/// Domain capabilities referenced by the context. Each is an alias for the
/// corresponding trait/module so the context keeps the same field set.
pub type AgentDomain = crate::effect::index::schema_reexports::Agent;
pub type ExperimentalArtifactDomain = crate::effect::index::schema_reexports::Artifact;
pub type AISDKDomain = crate::effect::index::schema_reexports::Model;
pub type CommandDomain = crate::effect::index::schema_reexports::Command;
pub type IntegrationDomain = crate::effect::index::schema_reexports::Integration;
pub type MCPDomain = crate::effect::index::schema_reexports::Mcp;
pub type ModelDomain = crate::effect::index::schema_reexports::Model;
pub type ProviderDomain = crate::effect::index::schema_reexports::Provider;
pub type ReferenceDomain = crate::effect::index::schema_reexports::Reference;
pub type RpcDomain = crate::effect::index::schema_reexports::Rpc;
pub type SessionDomain = crate::effect::index::schema_reexports::Model;
pub type ShellDomain = crate::effect::index::schema_reexports::Command;
pub type SkillDomain = crate::effect::index::schema_reexports::Skill;
pub type StorageDomain = crate::effect::index::schema_reexports::Tool;
pub type ToolDomain = crate::effect::index::schema_reexports::Tool;
pub type VcsDomain = crate::effect::index::schema_reexports::Vcs;
pub type WebSearchDomain = crate::effect::index::schema_reexports::WebSearch;
pub type WorktreeDomain = crate::effect::index::schema_reexports::Worktree;

/// The experimental subtree of the context. Stateless generation with a model
/// and a prompt: no session, history or tools. Video jobs are server-only for
/// now. Automations can be created, listed and deleted; creation fails while
/// automations are off where they would run. Push notifications can be sent,
/// edited or dropped before they are sent.
#[derive(Debug, Clone, Default)]
pub struct ExperimentalContext {
    /// `Pick<ExperimentalApi<unknown>["persistentPty"], "read">`
    pub terminal_read: bool,
    /// `Omit<ExperimentalGenerateApi<unknown>, "video">`: text and image only.
    pub generate_text: bool,
    pub generate_image: bool,
    pub artifact: ExperimentalArtifactDomain,
    /// `Pick<ExperimentalApi<unknown>["automation"], "create" | "list" | "delete">`
    pub automation_create: bool,
    pub automation_list: bool,
    pub automation_delete: bool,
    /// `ExperimentalPushDomain`: send, edit, drop notifications.
    pub push_send: bool,
    pub push_edit: bool,
    pub push_drop: bool,
}

/// Marker for the `event` domain capability (`EventDomain` in `event.ts`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EventDomainMarker;

/// The plugin effect context: everything a plugin can read and do.
#[derive(Debug, Clone, Default)]
pub struct Context {
    pub app: App,
    pub location: LocationInfo,
    pub options: PluginOptions,
    pub agent: AgentDomain,
    pub aisdk: AISDKDomain,
    pub command: CommandDomain,
    pub event: EventDomainMarker,
    pub experimental: ExperimentalContext,
    pub integration: IntegrationDomain,
    pub mcp: MCPDomain,
    pub model: ModelDomain,
    /// Deprecated: use `experimental.generate.text`.
    pub generate_text: bool,
    /// `Pick<PluginApi<unknown>, "list">`
    pub plugin_list: bool,
    pub provider: ProviderDomain,
    pub reference: ReferenceDomain,
    pub rpc: RpcDomain,
    pub session: SessionDomain,
    pub shell: ShellDomain,
    pub skill: SkillDomain,
    pub storage: StorageDomain,
    pub tool: ToolDomain,
    pub vcs: VcsDomain,
    pub websearch: WebSearchDomain,
    pub worktree: WorktreeDomain,
}

/// A plugin in effect form: an id plus a callback that runs once with the
/// context. The original returns `Effect<void, never, R>` scoped to `R`; the
/// port returns a plain `Result` with a unit payload.
#[derive(Clone)]
pub struct Plugin {
    pub id: String,
    pub effect: std::sync::Arc<dyn Fn(&Context) -> Result<(), String> + Send + Sync>,
}

impl std::fmt::Debug for Plugin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Plugin").field("id", &self.id).finish()
    }
}

/// `define(plugin)`: identity helper a plugin author calls to be explicit.
pub fn define(plugin: Plugin) -> Plugin {
    plugin
}
