//! Rust counterpart of the TypeScript module `romacode/services/site/src/i18n/content/areas/extensions.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { extensionPages, type ExtensionSlug } from "~/component/site/extension-data"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const extensionsSource_SOURCE: &str = r#"Object.fromEntries(
  extensionPages.map((extension) => [
    extension.slug,
    {
      name: extension.name,
      body: extension.body,
      title: extension.title,
      description: extension.description,
      intro: extension.intro,
      features: extension.features.map((feature) => ({ title: feature.title, body: feature.body })),
      install: extension.install.lead,
    },
  ]),
) as Record<
  ExtensionSlug,
  {
    name: string
    body: string
    title: string
    description: string
    intro: string
    features: { title: string"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The extension pages' English copy, by extension. */
 body: string }[]
    install: string
  }
>"#;
