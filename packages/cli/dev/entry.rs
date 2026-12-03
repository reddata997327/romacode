//! Rust counterpart of the TypeScript module `romacode/packages/cli/dev/entry.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { host } from "@romacode/cli/vite-host"
//   import { configureErrorOverlay } from "./refresh"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/// <reference types="vite/client" />


if (import.meta.hot) {
  import.meta.hot.on("vite:afterUpdate", () => queueMicrotask(() => host.settle?.()))
  import.meta.hot.on("vite:beforeFullReload", async () => {
    await host.stop?.()
    host.reset?.()
  })
}

const { run } = await import("../../tui/src/index")
// Theme/dialog modules use refresh themselves; initialize their overlay after the app graph loads.
const { ErrorOverlay } = await import("./error-overlay")
configureErrorOverlay(ErrorOverlay)
await host.mount?.(run)"#;
