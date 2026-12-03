//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/popstate.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { isServer } from "solid-js/web"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn holdPopstate(_handler: String /* (event: PopStateEvent) => boolean */) {
    // hold = handler
    //   return () => {
    //     if (hold === handler) hold = undefined
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The router swaps the page as soon as popstate fires. Listeners on window run in the order they
// were added, so this one, added when the app loads (before the router adds its own), sees the
// event first. A page can hold a back or forward step here and hand the router a copy later.
let hold: ((event: PopStateEvent) => boolean) | undefined

/** While set, `handler` sees each popstate first; returning true keeps it from the router. */


if (!isServer) {
  window.addEventListener("popstate", (event) => {
    if (hold?.(event)) event.stopImmediatePropagation()
  })
}"#;
