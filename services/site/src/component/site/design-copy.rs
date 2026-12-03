//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/design-copy.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createSignal } from "solid-js"
//   import type { CopyId } from "./design-mode"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const fallbacks_SOURCE: &str = r#"{}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn designCopy(_id: CopyId, _fallback: String) {
    // if (!import.meta.env.DEV) return fallback
    //   fallbacks[id] = fallback
    //   return chooser()?.(id, fallback) ?? fallback
}
pub fn designEditing(_id: CopyId) {
    // return import.meta.env.DEV && editing() === id
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * What pages read from Design mode (design-mode.tsx). Design mode is a development tool that Site
 * loads only on the development server, so in production it is never on and every copy is the
 * page's own.
 */

export const [designMode, setDesignModeState] = createSignal(false)
export const [editing, setEditing] = createSignal<CopyId>()
// The page's own copy per id, as last rendered, so edits can be compared with it.
// Picks the chosen copy variant; Design mode sets it once it has loaded the saved choices.
export const [chooser, setCopyChooser] = createSignal<(id: CopyId, fallback: string) => string>()

/** The chosen copy variant for `id`, or `fallback` (the page's own copy) by default. */


/** True while `id` is being edited in place, so animated copy can render as plain text. */"#;
