//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/service.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Plugin } from "@romacode/schema/plugin"
//   import type { Plugin as PluginDefinition } from "@romacode/plugin/effect/plugin"
//   import { Context, type Effect, type Exit } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub activate: String /* (plugins: readonly Generation[], failures?: readonly Failure[]) => Effect.Effect<void> */,
    pub list: String /* () => Effect.Effect<Plugin.Info[]> */,
    pub gui: String /* (id: Plugin.ID) => Effect.Effect<Plugin.GuiBundle | undefined> */,
    pub close: String /* (exit: Exit.Exit<unknown, unknown>) => Effect.Effect<void> */,
    pub awaitActivation: String /* Effect.Effect<void> */,
    pub hold: String /* () => Effect.Effect<Effect.Effect<void>> */,
    pub revision: String,
    pub source: Option<String /* Plugin.Source */>,
    pub features: Option<String /* Plugin.Features */>,
}
pub type Failure = String /* Plugin.Info & { readonly state: Extract<Plugin.State, { readonly status: "failed" }> } */; // original: type Failure = Plugin.Info & { readonly state: Extract<Plugin.State, { readonly status: "failed" }> }
pub type Generation = String /* PluginDefinition & {
  readonly revision: string
  readonly source?: Plugin.Source
  readonly features?: Plugin.Features
  /**
   * The package's `./gui-experimental` bundle: its file URL, the plugin's options, and an opaque revision that changes
   * with the plugin, its options or the bundle's content. A change to the bundle alone reloads it in the app without
   * restarting the server entry.
   
  readonly gui?: { readonly file: string */; // original: type Generation = PluginDefinition & {
  readonly revision: string
  readonly source?: Plugin.Source
  readonly features?: Plugin.Features
  /**
   * The package's `./gui-experimental` bundle: its file URL, the plugin's options, and an opaque revision that changes
   * with the plugin, its options or the bundle's content. A change to the bundle alone reloads it in the app without
   * restarting the server entry.
   
  readonly gui?: { readonly file: string
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const awaitActivation_SOURCE: &str = r#"Service.use((plugins) => plugins.awaitActivation)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The service tag lives apart from the layer so Session entry points can wait on activation without
// importing the plugin host, which itself depends on Session."#;
