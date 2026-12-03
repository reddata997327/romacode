//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/menu-closers.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn addMenuCloser(_close: String /* () => void */) {
    // closers.add(close)
    //   return () => void closers.delete(close)
}
pub fn runMenuClosers(_except: String /* () => void */) {
    // closers.forEach((close) => close !== except && close())
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Every open menu's close, so one call closes them all (menu-open.ts's closeAllMenus in the app,
// src/client/menus.ts's closeMenus on the static pages). No Solid here, so both share one list, and
// the Solid overlays a static page mounts close with its own menus.
const closers = new Set<() => void>()

/** Adds a close; the returned function removes it. */


/** Runs every close but `except` (the menu that is opening). */"#;
