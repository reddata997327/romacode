//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/gui/declarations.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Catalog, OS, StoreDeclaration } from "./core.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Stores = String /* Readonly<Record<string, StoreDeclaration>> */; // original: type Stores = Readonly<Record<string, StoreDeclaration>>
pub type Icons = String /* Readonly<Record<string, string>> */; // original: type Icons = Readonly<Record<string, string>>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Declarations {
    pub os: Option<Vec<String /* readonly OS */>>,
    pub i18n: Option<Catalog>,
    pub stores: Option<S>,
    pub icons: Option<I>,
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The stores a plugin's GUI may declare. */
/** The icons a plugin's GUI may declare: each icon's SVG document, by the icon's name. */
/**
 * What a plugin's GUI declares: its window state, its icons, its copy and the systems it runs on. `Plugin.define`
 * returns this for a definition without setups, so setups in other files are typed from it
 * (`Plugin.Setup<typeof definition>`). The host reads it before any setup runs. The plugin's id is not declared here:
 * the host assigns it (`ctx.id`), from the server plugin for a `./gui-experimental` bundle. Contracts are provided and
 * read at runtime, with `ctx.provide`, `ctx.use` and `ctx.main`.
 */"#;
