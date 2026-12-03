//! Rust counterpart of the TypeScript module `romacode/packages/core/src/agent.ts`.
//!
//! The agent registry: named assistant profiles ("build", "plan", "subagent", ...)
//! that sessions run under. Mirrors the TypeScript `Agent` service: an in-memory
//! registry keyed by agent ID, with a default-selection rule, an ordered listing
//! that puts the selected default first, and an `Updated` notification on change.
//!
//! Original imports:
//!   import { makeLocationNode } from "@romacode/util/effect/app-node"
//!   import { Array, Context, Effect, Layer, Types } from "effect"
//!   import { Agent } from "@romacode/schema/agent"
//!   import { Bus } from "./bus.js"
//!   import { State } from "./state.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::BTreeMap;

/// Branded agent identifier (TypeScript: `Agent.ID`, a branded string).
pub type ID = String;

/// Branded agent display name (TypeScript: `Agent.Name`).
pub type Name = String;

/// The default primary agent every instance ships with.
pub const defaultID: &str = "build";

/// Agent accent color, kept as a raw string for parity with the schema's
/// open string field (TypeScript: `Agent.Color`).
pub type Color = String;

/// Execution mode of an agent. `subagent` agents are not user-selectable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Primary,
    Subagent,
    All,
}

impl Mode {
    /// Parses the schema's `mode` literal; unknown strings map to `All`.
    pub fn parse(value: &str) -> Self {
        match value {
            "primary" => Mode::Primary,
            "subagent" => Mode::Subagent,
            _ => Mode::All,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Mode::Primary => "primary",
            Mode::Subagent => "subagent",
            Mode::All => "all",
        }
    }
}

/// One registered agent (TypeScript: `Agent.Info`).
///
/// Fields the runtime reads directly; free-form schema fields (prompt, model
/// refs, temperature, ...) are folded into `extra` so registry parity does not
/// depend on the schema crate.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Info {
    pub id: ID,
    pub name: Name,
    pub description: Option<String>,
    pub mode: Mode,
    /// Hidden agents never appear in user-facing pickers.
    pub hidden: bool,
    pub model: Option<String>,
    /// Agents a subagent may hand work back to are named here.
    pub allowedReturns: Vec<String>,
    /// Free-form schema payload preserved verbatim.
    pub extra: BTreeMap<String, String>,
}

impl Info {
    /// A minimal agent carrying just its identity (TypeScript: `Info.default(id)`).
    pub fn default_for(id: &str) -> Info {
        Info {
            id: id.to_string(),
            name: id.to_string(),
            ..Info::default()
        }
    }

    /// Whether a user may pick this agent directly: subagents and hidden
    /// agents are not selectable (TypeScript: `selectable`).
    fn selectable(&self) -> bool {
        self.mode != Mode::Subagent && !self.hidden
    }
}

/// Emitted whenever the agent registry changes (TypeScript: `Agent.Event.Updated`).
#[derive(Debug, Clone, PartialEq)]
pub struct EventUpdated;

/// The chosen agent for a request (TypeScript: `Selection`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Selection {
    pub id: ID,
    pub info: Option<Info>,
}

/// Mutable registry data (TypeScript: `Data`).
#[derive(Debug, Clone, Default)]
pub struct Data {
    pub agents: BTreeMap<ID, Info>,
    pub default: Option<ID>,
}

/// Editor API applied on top of the registry state (TypeScript: `Editor`).
///
/// The TypeScript editor hands closures a deep-mutable view; here the whole
/// `Data` is already mutable, so the editor is expressed as plain methods.
pub struct Editor<'a> {
    pub data: &'a mut Data,
}

impl<'a> Editor<'a> {
    /// All registered agents in insertion (BTreeMap: ID) order.
    pub fn list(&self) -> Vec<Info> {
        self.data.agents.values().cloned().collect()
    }

    pub fn get(&self, id: &str) -> Option<Info> {
        self.data.agents.get(id).cloned()
    }

    pub fn setDefault(&mut self, id: Option<ID>) {
        self.data.default = id;
    }

    /// Updates an agent, creating it from `Info::default_for` when absent
    /// (TypeScript: `editor.update`).
    pub fn update(&mut self, id: &str, f: impl FnOnce(&mut Info)) {
        let current = self
            .data
            .agents
            .entry(id.to_string())
            .or_insert_with(|| Info::default_for(id));
        f(current);
        current.id = id.to_string();
    }

    pub fn remove(&mut self, id: &str) {
        self.data.agents.remove(id);
    }
}

/// The default-selection rule (TypeScript: `selectedDefault`): the configured
/// default if selectable, then `build`, then the first selectable agent.
pub fn selectedDefault(data: &Data) -> Option<Info> {
    if let Some(configured) = data.default.as_deref().and_then(|id| data.agents.get(id)) {
        if configured.selectable() {
            return Some(configured.clone());
        }
    }
    if let Some(build) = data.agents.get(defaultID) {
        if build.selectable() {
            return Some(build.clone());
        }
    }
    data.agents.values().find(|agent| agent.selectable()).cloned()
}

/// Ordered listing with the selected default first (TypeScript: `list`).
pub fn orderedList(data: &Data) -> Vec<Info> {
    let agents = Editor { data }.list();
    match selectedDefault(data) {
        None => agents,
        Some(selected) => {
            let mut result = vec![selected.clone()];
            result.extend(agents.into_iter().filter(|agent| agent.id != selected.id));
            result
        }
    }
}

/// Registry interface (TypeScript: `Interface`), expressed as synchronous Rust.
pub trait Interface {
    fn get(&self, id: &str) -> Option<Info>;
    /// Resolves an agent by ID, falling back to the default selection.
    fn resolve(&self, id: Option<&str>) -> Option<Info>;
    /// Returns the agent a request runs under.
    fn select(&self, id: Option<&str>) -> Selection;
    fn list(&self) -> Vec<Info>;
}

/// Concrete registry (TypeScript: `Service`).
#[derive(Debug, Clone, Default)]
pub struct Service {
    data: Data,
}

impl Service {
    pub fn new() -> Service {
        Service::default()
    }

    /// Applies an editor function, then notifies listeners (the `Updated` bus
    /// event in the TypeScript layer).
    pub fn transform(&mut self, update: impl FnOnce(&mut Editor<'_>)) -> EventUpdated {
        let mut editor = Editor { data: &mut self.data };
        update(&mut editor);
        EventUpdated
    }

    /// Marks the registry dirty so the next read rebuilds; the base registry
    /// has no external inputs, so this only re-runs notification.
    pub fn reload(&mut self) -> EventUpdated {
        EventUpdated
    }
}

impl Interface for Service {
    fn get(&self, id: &str) -> Option<Info> {
        self.data.agents.get(id).cloned()
    }

    fn resolve(&self, id: Option<&str>) -> Option<Info> {
        match id {
            Some(id) => self.data.agents.get(id).cloned(),
            None => selectedDefault(&self.data),
        }
    }

    fn select(&self, id: Option<&str>) -> Selection {
        match id {
            Some(id) => Selection {
                id: id.to_string(),
                info: self.data.agents.get(id).cloned(),
            },
            None => {
                let info = selectedDefault(&self.data);
                Selection {
                    id: info.as_ref().map(|info| info.id.clone()).unwrap_or_else(|| defaultID.to_string()),
                    info,
                }
            }
        }
    }

    fn list(&self) -> Vec<Info> {
        orderedList(&self.data)
    }
}
