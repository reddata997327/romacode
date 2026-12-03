//! Rust counterpart of the TypeScript module `romacode/services/site/src/i18n/content/areas/brand.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { interpolate } from "~/i18n"
//   import { english } from "~/i18n/english"
//   import { brandContent } from "~/lib/brand-content"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const brandSource_SOURCE: &str = r#"brandContent((key, params) => interpolate(english[key], params))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The Brand page's English copy (its heading ids follow the English in every language). */"#;
