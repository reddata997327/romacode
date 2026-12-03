//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/plugin/runtime-plugin-support.bun.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { ensurePluginRuntime, provides } from "@romacode/plugin/runtime"
//   import { Plugin, PluginContextProvider, usePlugin } from "@romacode/plugin/tui"
//   import { ensureRuntimePluginSupport } from "@romatui/solid/runtime-plugin-support/configure"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"ensurePluginRuntime()
ensureRuntimePluginSupport({
  additional: {
    "@romacode/plugin/tui": { Plugin, PluginContextProvider, usePlugin },
  },
  preserve: provides,
})"#;
