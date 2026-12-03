//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/markdown-key.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const markdownKey: &str = "romacode-markdown-view";
pub fn markdownShortcut(_view: String /* { prefetch: () => void; toggle: () => void; shown: () => boolean } */) {
    // let last = { key: "", time: 0 }
    //   return (event: KeyboardEvent) => {
    //     if (event.metaKey || event.ctrlKey || event.altKey || event.repeat) return
    //     if ((event.target as Element).closest?.("input, textarea, select, [contenteditable]")) return
    //     const key = event.key.toLowerCase()
    //     if (key === "m") view.prefetch()
    //     const quick = last.key === "m" && event.timeStamp - last.time < 600
    //     last = { key, time: event.timeStamp }
    //     if (key !== "d" || !quick) return
    //     last = { key: "", time: 0 }
    //     window.__ocFunnel?.push({
    //       event: {
    //         name: "ui.clicked",
    //         action: "clicked",
    //         target: `markdown-view:${view.shown() ? "off" : "on"}`,
    //         properties: { via: "shortcut" },
    //       },
    //       at: performance.now(),
    //     })
    //     view.toggle()
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Session storage key: whether the reader has the Markdown view on, so a reload or the next page keeps
 * it. On its own, so the static pages' Markdown view (src/client/overlays/markdown.tsx) reads it
 * without use-markdown.ts's language context.
 */
/**
 * The keydown listener for the Markdown view's shortcut, "m" then "d" (Site, and src/client/entry.ts
 * on the static pages): "m" starts loading the view, and "d" within 600ms toggles it, reported to the
 * funnel's queue (lib/funnel.ts) as the switch reports its own clicks. Not while typing or with a
 * modifier.
 */"#;
