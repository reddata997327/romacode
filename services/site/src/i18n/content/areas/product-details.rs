//! Rust counterpart of the TypeScript module `romacode/services/site/src/i18n/content/areas/product-details.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { PageSlug } from "~/component/site/product-data"
//   import { productDetails } from "~/component/site/product-details"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const productDetailsSource_SOURCE: &str = r#"Object.fromEntries(
  Object.entries(productDetails).map(([slug, detail]) => [
    slug,
    {
      title: detail.title,
      description: detail.description,
      intro: detail.intro,
      features: detail.features.map((feature) => ({ title: feature.title, body: feature.body })),
      showcase: detail.showcase.map((row) => ({ title: row.title, body: row.body })),
    },
  ]),
) as Record<
  PageSlug,
  {
    title: string
    description: string
    intro: string
    features: { title: string"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The product pages' English copy, by product. */
 body: string }[]
    showcase: { title: string; body: string }[]
  }
>"#;
