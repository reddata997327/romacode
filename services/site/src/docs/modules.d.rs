//! Rust counterpart of the TypeScript module `romacode/services/site/src/docs/modules.d.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The slug of every docs page, by set (vite.ts), so the Worker knows them without loading any content.
declare module "virtual:docs-pages" {
  export const docsSlugs: Record<"latest" | "v1", string[]>
}

// Solid's Babel preset ships no types; vite.ts passes it straight to Babel.
declare module "babel-preset-solid" {
  import type { PluginItem } from "@babel/core"
  const preset: PluginItem
  export default preset
}"#;
