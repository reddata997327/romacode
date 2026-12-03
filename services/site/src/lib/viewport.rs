//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/viewport.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createSignal, onCleanup } from "solid-js"
//   import { getRequestEvent, isServer } from "solid-js/web"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const viewportContent_SOURCE: &str = r#"() =>
  (isServer ? getRequestEvent()?.locals.viewportCover : (changed(), callers.size > 0))
    ? "width=device-width, initial-scale=1, viewport-fit=cover"
    : "width=device-width, initial-scale=1""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn useViewportCover() {
    // if (isServer) {
    //     const event = getRequestEvent()
    //     if (event) event.locals.viewportCover = true
    //     return
    //   }
    //   const caller = {}
    //   callers.add(caller)
    //   setChanged()
    //   onCleanup(() => {
    //     callers.delete(caller)
    //     setChanged()
    //   })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The one viewport tag (app.tsx). The new site's pages (Site) run under the notch and home indicator
// and pad their edge elements by the safe-area insets; the Console's pages keep the plain viewport.
// The server reads the flag when it renders the <head> tags, after the page has rendered. The
// browser keeps the mounted callers in a plain set, not a counter signal: a client navigation runs
// inside a transition, which forks signal values and lost a count.
const callers = new Set<object>()
const [changed, setChanged] = createSignal(undefined, { equals: false })

/** Asks for viewport-fit=cover while the calling component is mounted. */"#;
