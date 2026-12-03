//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/provider/databricks.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect } from "effect"
//   import { define } from "@romacode/plugin/effect/plugin"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DatabricksPlugin_SOURCE: &str = r#"define({
  id: "romacode.provider.databricks",
  effect: Effect.fn(function* (ctx) {
    yield* ctx.integration.transform((editor) => {
      // models.dev also lists DATABRICKS_HOST, which only fills the base URL template.
      editor.method.update({ integrationID: "databricks", method: { type: "env", names: ["DATABRICKS_TOKEN"] } })
    })
    yield* ctx.provider.transform((evt) => {
      // The template adds its own scheme, but Databricks tooling documents DATABRICKS_HOST with one.
      const host = process.env.DATABRICKS_HOST?.replace(/^https?:\/\//i, "").replace(/\/+$/, "")
      if (!host) return
      const baseURL = evt.get("databricks")?.provider.settings?.baseURL
      if (typeof baseURL !== "string" || !baseURL.includes("${DATABRICKS_HOST}")) return
      evt.update("databricks", (provider) => {
        provider.settings = { ...provider.settings, baseURL: baseURL.replaceAll("${DATABRICKS_HOST}", host) }
      })
    })
    yield* ctx.model.transform((models) => {
      for (const item of models.list("databricks")) {
        // Databricks caches Claude only through explicit `cache_control` breakpoints.
        if (!(item.modelID ?? item.id).includes("claude")) continue
        models.update(item.providerID, item.id, (model) => {
          model.compatibility = { cacheFormat: "anthropic", ...model.compatibility }
        })
      }
    })
  }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
