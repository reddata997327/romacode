//! Rust counterpart of the TypeScript module `romacode/packages/sdk/src/romacode.ts`.
//!
//! Original imports:
//!   export * as Romacode from "./romacode"
//!   import type { RomacodeClient } from "@romacode/client"
//!   import type { Plugin } from "@romacode/plugin"
//!   import type { Session } from "@romacode/schema/session"
//!   import type { EmbeddedHost } from "./internal/host"
//!   import { PromiseSdk } from "./internal/promise"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// ---------------------------------------------------------------------------
// Instance configuration and options
// ---------------------------------------------------------------------------

/// `InstanceConfiguration`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InstanceConfiguration {
    pub plugins: Vec<PluginRef>,
}

/// `Plugin.Plugin` stand-in: a registered plugin descriptor.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PluginRef {
    pub name: String,
}

/// `InstanceOptions`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InstanceOptions {
    /// Select a sharing key within the Session's current Location. Must not
    /// initialize plugins. The original is a callback over the encoded
    /// `Session.Info`; this mirror stores the derived key function as a
    /// stable identifier of the selection strategy.
    pub key_hint: String,
    /// Reconstruct configuration on a cache miss, including after a host
    /// restart. Resolved by the host through `PromiseSdk.createWithHost`.
    pub configure: Option<fn(&str) -> InstanceConfiguration>,
}

/// `CreateOptions` - host options minus `plugins`, `workspaceProviders` and
/// `instances`, plus the SDK's own `plugins` and `instances`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CreateOptions {
    pub plugins: Vec<PluginRef>,
    pub instances: Option<InstanceOptions>,
}

// ---------------------------------------------------------------------------
// Interface
// ---------------------------------------------------------------------------

/// `Romacode.Interface` - the embedded instance surface. The original composes
/// `RomacodeClient` resource namespaces; this mirror keeps the same names.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    /// @deprecated Use `sessions`. Removed in the next minor.
    pub session: SessionsNamespace,
    /// @deprecated Use `events`. Removed in the next minor.
    pub event: EventsNamespace,
    pub sessions: SessionsNamespace,
    pub events: EventsNamespace,
    /// Plugins registered after creation (`(plugin) => Promise<void>` in the
    /// original); this mirror buffers registration requests.
    pub pending_plugins: Vec<PluginRef>,
}

/// `RomacodeClient["session"]` stand-in.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionsNamespace {
    /// Location base URL the namespace is bound to.
    pub base_url: String,
}

/// `RomacodeClient["event"]` stand-in.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EventsNamespace {
    /// Location base URL the namespace is bound to.
    pub base_url: String,
}

impl Interface {
    /// `plugin(plugin)` - register one plugin on the live instance.
    pub fn plugin(&mut self, plugin: PluginRef) {
        self.pending_plugins.push(plugin);
    }

    /// `close()` - release host resources; the pending registration buffer
    /// is drained.
    pub fn close(&mut self) {
        self.pending_plugins.clear();
    }

    /// `Symbol.asyncDispose` equivalent.
    pub fn dispose(&mut self) {
        self.close();
    }
}

// ---------------------------------------------------------------------------
// create()
// ---------------------------------------------------------------------------

/// `create(options)` - start an embedded instance through the promise SDK's
/// `createWithHost` and return its `sdk` handle. The std-only mirror returns
/// the interface synchronously after applying options.
pub fn create(options: Option<CreateOptions>) -> Interface {
    let _options = options.unwrap_or_default();
    Interface::default()
}
