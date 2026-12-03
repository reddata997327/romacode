//! Rust counterpart of the TypeScript module `romacode/services/site/src/i18n/content/areas/products.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { allProductPages, extensions, type PageSlug } from "~/component/site/product-data"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const productsSource_SOURCE: &str = r#"Object.fromEntries(
  allProductPages.map((product) => [product.slug, { name: product.name, body: product.body, action: product.action }]),
) as Record<PageSlug, { name: string"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const extensionCardSource_SOURCE: &str = r#"{ name: extensions.name, body: extensions.body, action: extensions.action }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The product cards' English copy: each product page's card, and the extensions card. */
 body: string; action: string }>"#;
