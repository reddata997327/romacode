//! Rust counterpart of the TypeScript module `romacode/services/site/src/client/dom.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { clientStrings } from "./strings"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const $_SOURCE: &str = r#"<T extends Element = HTMLElement>(selector: string, root: ParentNode = document) =>
  root.querySelector<T>(selector)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const $$_SOURCE: &str = r#"<T extends Element = HTMLElement>(selector: string, root: ParentNode = document) => [
  ...root.querySelectorAll<T>(selector),
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const on_SOURCE: &str = r#"<K extends keyof DocumentEventMap>(
  type: K,
  listener: (event: DocumentEventMap[K]) => void,
  options?: AddEventListenerOptions,
) => document.addEventListener(type, listener, options)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const target_SOURCE: &str = r#"(event: Event) =>
  (event.target instanceof Element ? event.target : (event.target as Node | null)?.parentElement) ?? document.body"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const site_SOURCE: &str = r#"$("[data-site]")!"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const html_SOURCE: &str = r#"document.documentElement"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const reducedMotion_SOURCE: &str = r#"() => matchMedia("(prefers-reduced-motion: reduce)").matches"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const wait_SOURCE: &str = r#"(ms: number) => new Promise((done) => setTimeout(done, ms))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn t(_key: String /* (typeof clientStrings)[number] */, _params: String /* Record<string */, _string_: String) {
    // strings ??= JSON.parse(site.dataset.strings ?? "{}") as Record<string, string>
    //   return (strings[key] ?? key).replace(/\{\{(\w+)\}\}/g, (raw, name: string) => params?.[name] ?? raw)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Small helpers for the static pages' script (entry.ts) and their islands.

/** The element an event happened on, for `closest` (a text node's parent). */
let strings: Record<string, string> | undefined

/** One of `clientStrings` with its {{params}} filled in. */"#;
