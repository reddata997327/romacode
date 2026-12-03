//! Rust counterpart of the TypeScript module `romacode/services/site/src/routes/terminal.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { ProductPage } from "~/component/site/product-page"
//   import { productAreas } from "~/component/site/product-data"
//   import { productChangelog } from "~/lib/changelog"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const route_SOURCE: &str = r#"{ preload: () => productChangelog(productAreas.terminal!) }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn Page() {
    // return <ProductPage slug="terminal" />
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Hovering or focusing a link here (a carousel card, say) starts loading the page's changelog."#;
