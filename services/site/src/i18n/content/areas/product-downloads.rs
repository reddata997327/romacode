//! Rust counterpart of the TypeScript module `romacode/services/site/src/i18n/content/areas/product-downloads.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { allProductPages, type PageSlug } from "~/component/site/product-data"
//   import { productDownloads } from "~/lib/download-content"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const productDownloadsSource_SOURCE: &str = r#"Object.fromEntries(
  allProductPages.map((product) => [product.slug, productDownloads(product.slug, (path) => path)]),
) as Record<PageSlug, ReturnType<typeof productDownloads>>"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Each product page's Download section in English, with plain paths (pages localize their own links). */"#;
