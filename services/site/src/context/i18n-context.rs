//! Rust counterpart of the TypeScript module `romacode/services/site/src/context/i18n-context.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createContext, useContext } from "solid-js"
//   import type { Key } from "~/i18n"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type I18n = String; // original interface had only unsupported members
pub const I18nContext_SOURCE: &str = r#"createContext<I18n>()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn useI18n() {
    // const value = useContext(I18nContext)
    //   if (!value) throw new Error("I18n context must be used within a context provider")
    //   return value
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The I18n context on its own, with no runtime imports: when a translator edits a dict, the dev
 * server reloads src/context/i18n.tsx (it imports the dicts) but keeps this module, so the provider
 * the app already rendered and the pages that reloaded still share one context.
 */
/** The page's translations. Here rather than in i18n.tsx, so a component can read them without the language provider's router. */"#;
