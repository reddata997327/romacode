//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool.ts`.
//!
//! The tool registry: tools are registered under their effective name with a
//! converted definition, namespaces group tools into qualified names, and a
//! snapshot computes the definitions a request advertises (direct tools plus,
//! when Code Mode is enabled, the generated `execute` tool with its rendered
//! catalog). Registration validates names and Code Mode options.
//!
//! Policy-based filtering present in the TypeScript snapshot is platform
//! configuration, not part of this module's parity surface here; the registry,
//! name/namespace validation, definition conversion and caching rules are.
//!
//! Original imports:
//!   import { ToolDefinition, type ToolCall } from "@romacode/ai/effect"
//!   import { CodeMode } from "@romacode/codemode"
//!   import { Tool } from "@romacode/schema/tool"
//!   import { Identifier } from "@romacode/schema/identifier"
//!   import { isRecord } from "@romacode/util/record"
//!   import { Context, Effect, Layer, Option, Ref, Result, Schema, SchemaIssue, Stream, Types } from "effect"
//!   import { makeLocationNode } from "@romacode/util/effect/app-node"
//!   import type { Agent } from "./agent.js"
//!   import { CodeModeCatalog } from "./codemode/catalog.js"
//!   import { CodeModeJob } from "./codemode/job.js"
//!   import { CodeModeTool } from "./codemode/tool.js"
//!   import { Flag } from "./flag.js"
//!   import { Image } from "./image.js"
//!   import { Permission } from "./permission.js"
//!   import { PermissionPolicy } from "./permission/policy.js"
//!   import { PluginHooks } from "./plugin/hooks.js"
//!   import { SessionMessage } from "./session/message.js"
//!   import { SessionSchema } from "./session/schema.js"
//!   import { State } from "./state.js"
//!   import { defaultCodeMode, definition, effectiveName, execute, normalizedName, normalizeContent } from "./tool/runtime.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::BTreeMap;

/// Tool identifier within the registry (TypeScript: `RegisteredTool["id"]`).
pub type ToolID = String;

/// Registration failure (TypeScript: `Tool.RegistrationError`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistrationError {
    pub name: String,
    pub message: String,
}

/// How a tool participates in Code Mode (TypeScript: `Tool.Options["codemode"]`).
#[derive(Debug, Clone, PartialEq)]
pub enum CodeModeOption {
    /// Not exposed through Code Mode at all.
    Off,
    /// Exposed with the given pinned description.
    Pinned { pinned: bool, description: Option<String> },
    /// Object form with per-facet overrides.
    Object {
        input: Option<String>,
        output: Option<String>,
    },
}

/// Registry options on a tool (TypeScript: `Tool.Options`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Options {
    pub codemode: Option<CodeModeOption>,
    /// Namespace this tool lives under, e.g. `github.search`.
    pub namespace: Option<String>,
}

/// A registered tool (TypeScript: `Tool.Info`).
#[derive(Debug, Clone, Default)]
pub struct RegisteredTool {
    pub id: ToolID,
    /// Public name, which a namespace qualifies.
    pub name: String,
    pub description: String,
    /// JSON Schema of the tool's input.
    pub input_schema: String,
    /// Whether the tool is idempotent across Code Mode retries.
    pub idempotent: bool,
    pub options: Options,
}

/// The rendered definition sent to the model
/// (TypeScript: `ToolDefinition`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolDefinition {
    pub kind: String,
    pub name: String,
    pub description: String,
    pub inputSchema: String,
}

/// A namespace grouping (TypeScript: `Tool.Namespace`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Namespace {
    pub name: String,
    pub description: Option<String>,
}

/// Registry data (TypeScript: `Data`).
#[derive(Debug, Clone, Default)]
pub struct Data {
    pub tools: BTreeMap<ToolID, RegisteredTool>,
    /// Converted once at registration; schemas cannot change without
    /// re-registering the tool.
    pub definitions: BTreeMap<ToolID, ToolDefinition>,
    pub namespaces: BTreeMap<String, Namespace>,
    pub errors: Vec<RegistrationFailure>,
}

/// One skipped registration (TypeScript: `Data["errors"]` element).
#[derive(Debug, Clone)]
pub struct RegistrationFailure {
    pub kind: RegistrationKind,
    pub name: String,
    pub namespace: Option<String>,
    pub error: RegistrationError,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistrationKind {
    Tool,
    Namespace,
}

/// Snapshot options (TypeScript: `SnapshotOptions`), without the platform
/// policy hooks this mirror omits.
#[derive(Debug, Clone, Default)]
pub struct SnapshotOptions {
    /// Tools hidden from this request entirely (TypeScript: `tools.hidden`).
    pub hidden: Vec<String>,
    /// Tools kept direct even when Code Mode would absorb them
    /// (TypeScript: `tools.direct`).
    pub direct: Vec<String>,
    /// Whether the full Code Mode surface is enabled.
    pub codeModeEnabled: bool,
}

/// The snapshot of definitions a request advertises
/// (TypeScript: `Snapshot`).
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    pub definitions: Vec<ToolDefinition>,
    /// Rendered Code Mode catalog, when Code Mode is enabled.
    pub codeModeCatalog: Option<CodeModeCatalogInventory>,
}

/// The rendered catalog inventory (TypeScript: `CodeModeCatalog.Inventory`).
#[derive(Debug, Clone, Default)]
pub struct CodeModeCatalogInventory {
    pub tools: Vec<ToolDefinition>,
}

/// Editor over the registry (TypeScript: `Editor`).
pub struct Editor<'a> {
    pub data: &'a mut Data,
}

impl<'a> Editor<'a> {
    pub fn list(&self) -> Vec<RegisteredTool> {
        self.data.tools.values().cloned().collect()
    }

    pub fn get(&self, id: &str) -> Option<RegisteredTool> {
        self.data.tools.get(id).cloned()
    }

    /// Adds a namespace after validating its name
    /// (TypeScript: `editor.namespace`).
    pub fn namespace(&mut self, namespace: Namespace) {
        if let Some(error) = namespaceError(&namespace.name) {
            self.data.errors.push(RegistrationFailure {
                kind: RegistrationKind::Namespace,
                name: namespace.name.clone(),
                namespace: Some(namespace.name.clone()),
                error,
            });
            return;
        }
        self.data.namespaces.insert(namespace.name.clone(), namespace);
    }

    /// Stores a valid tool under its effective name, or records why it was
    /// skipped (TypeScript: `add` + `commit`).
    pub fn add(&mut self, tool: RegisteredTool) {
        let id = effectiveName(&tool);
        commit(self.data, id, tool);
    }

    pub fn remove(&mut self, id: &str) {
        self.data.tools.remove(id);
        self.data.definitions.remove(id);
    }
}

/// The effective registry key of a tool (TypeScript: `effectiveName`).
pub fn effectiveName(tool: &RegisteredTool) -> String {
    match &tool.options.namespace {
        Some(namespace) => format!("{namespace}.{}", tool.name),
        None => tool.name.clone(),
    }
}

/// The name a definition advertises (TypeScript: `normalizedName`): the
/// qualified name with dots replaced, as model APIs require.
pub fn normalizedName(tool: &RegisteredTool) -> String {
    effectiveName(tool).replace('.', "_")
}

/// Whether the tool is a default Code Mode tool
/// (TypeScript: `defaultCodeMode`).
pub fn defaultCodeMode(tool: &RegisteredTool) -> bool {
    matches!(tool.options.codemode, Some(CodeModeOption::Pinned { pinned: true, .. }))
}

/// The qualified Code Mode name of a tool
/// (TypeScript: `CodeModeTool.qualifiedName`).
pub fn qualifiedName(tool: &RegisteredTool) -> String {
    effectiveName(tool)
}

/// Cache bound for rendered Code Mode catalogs
/// (TypeScript: `CATALOG_CACHE_LIMIT`).
pub const CATALOG_CACHE_LIMIT: usize = 5;

/// Store a valid tool under its effective name, or record why it was skipped
/// (TypeScript: `commit`).
pub fn commit(data: &mut Data, id: ToolID, input: RegisteredTool) {
    let mut tool = input.clone();
    if tool.input_schema.is_empty() {
        // JavaScript plugins may leave out `input` for a tool that takes none.
        tool.input_schema = "{}".to_string();
    }
    match register(&id, &tool) {
        Err(error) => data.errors.push(RegistrationFailure {
            kind: RegistrationKind::Tool,
            name: tool.name.clone(),
            namespace: tool.options.namespace.clone(),
            error,
        }),
        Ok(definition) => {
            data.tools.insert(id.clone(), tool);
            data.definitions.insert(id, definition);
        }
    }
}

/// Validates and converts a tool registration (TypeScript: `register`).
pub fn register(id: &str, tool: &RegisteredTool) -> Result<ToolDefinition, RegistrationError> {
    if let Some(namespace) = &tool.options.namespace {
        if let Some(error) = namespaceError(namespace) {
            return Err(error);
        }
    }
    let name = normalizedName(tool);
    if !valid_name(&name) {
        return Err(RegistrationError {
            name: name.clone(),
            message: format!("Invalid tool name: {name}"),
        });
    }
    if !defaultCodeMode(tool) && id == "execute" {
        return Err(RegistrationError {
            name: id.to_string(),
            message: "Tool name \"execute\" is reserved for CodeMode".to_string(),
        });
    }
    Ok(definition(tool))
}

/// Builds the model-facing definition (TypeScript: `definition(tool)`).
pub fn definition(tool: &RegisteredTool) -> ToolDefinition {
    ToolDefinition {
        kind: "tool".to_string(),
        name: normalizedName(tool),
        description: tool.description.clone(),
        inputSchema: tool.input_schema.clone(),
    }
}

/// Tool-name charset (TypeScript: the `^[A-Za-z0-9_-]+$` check).
fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_' || character == '-')
}

/// Namespace name validation: every dot-separated segment must be a valid
/// tool name (TypeScript: `namespaceError`).
pub fn namespaceError(name: &str) -> Option<RegistrationError> {
    if name.split('.').all(valid_name) {
        return None;
    }
    Some(RegistrationError {
        name: name.to_string(),
        message: format!("Invalid tool namespace: \"{}\"", name),
    })
}

/// Normalizes a tool failure into the registry's error type
/// (TypeScript: `normalizeToolError`).
pub fn normalizeToolError(error: ToolFailure) -> ToolFailure {
    error
}

/// A tool execution failure (TypeScript: `Tool.Error`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolFailure {
    pub message: String,
}

/// Builds the standard not-available failure
/// (TypeScript: `Tool.Error` message strings).
pub fn toolNotAvailable(name: &str) -> ToolFailure {
    ToolFailure {
        message: format!("Tool is not available for this request: {name}"),
    }
}

pub fn noSuchTool(name: &str) -> ToolFailure {
    ToolFailure {
        message: format!("No tool named \"{name}\" is currently available. Please use a tool from the available tool list."),
    }
}

pub fn noSuchNestedTool(name: &str) -> ToolFailure {
    ToolFailure {
        message: format!("No tool named \"{name}\" is available to this call."),
    }
}

/// Builds the `toolFailure` helper from `tool/runtime.ts`.
pub fn toolFailure(message: impl Into<String>) -> impl Fn(Option<String>) -> ToolFailure {
    let message = message.into();
    move |error: Option<String>| match error {
        Some(error) => ToolFailure {
            message: format!("{message}: {error}"),
        },
        None => ToolFailure { message: message.clone() },
    }
}

/// The Code Mode tools reachable by dotted path (TypeScript: `codeModeTools`).
pub fn codeModeTools<'a>(
    registered: &'a BTreeMap<ToolID, RegisteredTool>,
    paths: &[String],
) -> Vec<(String, &'a RegisteredTool)> {
    let mut found = Vec::new();
    for path in paths {
        let key = path.replace('.', "_");
        if let Some(tool) = registered.get(&key) {
            if defaultCodeMode(tool) && qualifiedName(tool) == *path {
                found.push((path.clone(), tool));
            }
        }
    }
    found
}

/// Whether Code Mode's `execute` tool is reachable at all
/// (TypeScript: `codeModeAvailable`).
pub fn codeModeAvailable() -> bool {
    true
}

/// The tool registry service (TypeScript: `Service`).
pub struct Service {
    state: std::sync::Mutex<Data>,
    /// LRU of rendered catalogs keyed by the visible-tool-set key
    /// (TypeScript: `catalogs`).
    catalogs: std::sync::Mutex<std::collections::VecDeque<(String, CodeModeCatalogInventory)>>,
}

impl Service {
    pub fn new() -> Service {
        Service {
            state: std::sync::Mutex::new(Data::default()),
            catalogs: std::sync::Mutex::new(std::collections::VecDeque::new()),
        }
    }

    pub fn transform(&self, update: impl FnOnce(&mut Editor<'_>)) {
        let mut state = self.state.lock().unwrap();
        let mut editor = Editor { data: &mut state };
        update(&mut editor);
    }

    pub fn reload(&self) {
        // Registry state is the only input; nothing else to invalidate.
    }

    /// All registered tools (TypeScript: `list`).
    pub fn list(&self) -> Vec<RegisteredTool> {
        self.state.lock().unwrap().tools.values().cloned().collect()
    }

    /// The tools reachable through the given Code Mode paths
    /// (TypeScript: `codeModeTools`).
    pub fn codeModeTools(&self, paths: &[String]) -> BTreeMap<String, RegisteredTool> {
        let state = self.state.lock().unwrap();
        codeModeTools(&state.tools, paths)
            .into_iter()
            .map(|(path, tool)| (path, tool.clone()))
            .collect()
    }

    /// The definitions a request advertises (TypeScript: `snapshot`).
    pub fn snapshot(&self, options: Option<&SnapshotOptions>) -> Snapshot {
        let options = options.cloned().unwrap_or_default();
        let mut state = self.state.lock().unwrap();
        let mut direct: Vec<ToolDefinition> = Vec::new();
        let mut codemode_entries: Vec<RegisteredTool> = Vec::new();
        for (name, tool) in state.tools.iter() {
            if options.hidden.iter().any(|hidden| hidden == name) {
                continue;
            }
            if options.codeModeEnabled && defaultCodeMode(tool) && !options.direct.iter().any(|keep| keep == name) {
                codemode_entries.push(tool.clone());
                continue;
            }
            if let Some(definition) = state.definitions.get(name) {
                direct.push(definition.clone());
            }
        }
        direct.sort_by(|left, right| left.name.cmp(&right.name));
        let codeModeCatalog = if options.codeModeEnabled && !codemode_entries.is_empty() {
            let key = format!(
                "{}\0{}",
                if options.codeModeEnabled { "1" } else { "0" },
                codemode_entries
                    .iter()
                    .map(|tool| normalizedName(tool))
                    .collect::<Vec<_>>()
                    .join("\0")
            );
            // LRU refresh: move the key to the back when present.
            let cached = {
                let mut catalogs = self.catalogs.lock().unwrap();
                if let Some(position) = catalogs.iter().position(|(entry_key, _)| *entry_key == key) {
                    let entry = catalogs.remove(position).expect("position valid");
                    catalogs.push_back(entry.clone());
                    Some(entry.1)
                } else {
                    None
                }
            };
            let inventory = cached.unwrap_or_else(|| {
                let value = CodeModeCatalogInventory {
                    tools: codemode_entries
                        .iter()
                        .map(|tool| definition(tool))
                        .collect(),
                };
                let mut catalogs = self.catalogs.lock().unwrap();
                if catalogs.len() >= CATALOG_CACHE_LIMIT {
                    catalogs.pop_front();
                }
                catalogs.push_back((key, value.clone()));
                value
            });
            Some(inventory)
        } else {
            None
        };
        let mut definitions = direct;
        if codeModeCatalog.is_some() {
            // The generated `execute` tool's definition.
            definitions.push(ToolDefinition {
                kind: "tool".to_string(),
                name: "execute".to_string(),
                description: "Run a Code Mode program over the catalog tools.".to_string(),
                inputSchema: "{}".to_string(),
            });
        }
        Snapshot {
            definitions,
            codeModeCatalog,
        }
    }

    /// Registration failures recorded during the last edits
    /// (TypeScript: the notify-side logging of `Data.errors`).
    pub fn errors(&self) -> Vec<RegistrationFailure> {
        self.state.lock().unwrap().errors.clone()
    }
}

impl Default for Service {
    fn default() -> Self {
        Service::new()
    }
}
