//! Rust counterpart of the TypeScript module `romacode/services/site/src/i18n/content/areas/apps.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { anomalyProducts } from "~/component/site/links"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const appsSource_SOURCE: &str = r#"Object.fromEntries(
  anomalyProducts.map((app) => [app.id, { category: app.category, body: app.body }]),
) as Record<(typeof anomalyProducts)[number]["id"], { category: string"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Anomaly's other apps' English copy, by app. */
 body: string }>"#;
