//! Rust counterpart of the TypeScript module `romacode/services/data/og.config.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineConfig } from "cf/config"
//   import { stage, stageAccount } from "./stage"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ogWorkerName_SOURCE: &str = r#"(mode: string | undefined) => `romacode-data-og-${stage(mode)}`"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The private Worker that renders the data pages' Open Graph images (packages/data/app/src/og/worker.ts). It has no
// URL or route; the data Worker reaches it through its OG_WORKER Service Binding. It is its own Worker so the data
// Worker doesn't load the Wasm engines and fonts it ships as modules (script/build.ts).
export default defineConfig(({ mode }) => ({
  // Anomaly
  accountId: stageAccount(stage(mode)),
  worker: {
    name: ogWorkerName(mode),
    compatibilityDate: "2026-07-01",
    workersDev: false,
    previewUrls: false,
    observability: { enabled: true },
  },
}))"#;
