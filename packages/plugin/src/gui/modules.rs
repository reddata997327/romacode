//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/gui/modules.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const pluginSharedModules: Vec<&str> = vec!["effect", "@romacode/plugin/gui", "@romacode/plugin/gui/main", "@romacode/plugin/rpc", "@romacode/schema/rpc", "@romacode/client", "@romacode/client/effect"];
pub const pluginWindowModules: Vec<&str> = vec!["solid-js", "solid-js/web", "solid-js/store", "@romacode/plugin/gui/file", "@romacode/plugin/gui/review", "@romacode/plugin/gui/browser", "@romacode/client/solid"];
pub type PluginModule = String /* (typeof pluginSharedModules)[number] | (typeof pluginWindowModules)[number] */; // original: type PluginModule = (typeof pluginSharedModules)[number] | (typeof pluginWindowModules)[number]

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The module lists only: `gui()` reads them at build time, so this file imports nothing.

/**
 * The modules a plugin's `./gui-experimental` bundle may require that both processes provide, each its own instance.
 * Main maps `@romacode/plugin/gui` to the main SDK and a window maps `@romacode/plugin/gui/main` to the window SDK:
 * both export the same `Plugin`, `Store`, `Ipc`, `Contract` and `Registry`, so one definition and contract serve both
 * processes. `@romacode/plugin/rpc` is here because a plugin's `./rpc` contract imports it, and its GUI imports that
 * contract.
 */
/**
 * The modules only a window provides to a plugin's `./gui-experimental` bundle; main gives the bundle an inert
 * placeholder.
 */
/** A module name in `pluginSharedModules` or `pluginWindowModules`. */"#;
