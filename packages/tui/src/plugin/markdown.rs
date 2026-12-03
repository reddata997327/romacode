//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/plugin/markdown.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createMarkdownCodeBlockRenderer, type MarkdownCodeBlockRenderer } from "@opentui/core"
//   import { isShallowEqual } from "remeda"
//   import { createMemo } from "solid-js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn createMarkdownRenderer(_sources: String /* () => ReadonlyArray<Readonly<Record<string */, _MarkdownCodeBlockRenderer___: String) {
    // // Changing renderBlock makes OpenTUI destroy and rebuild every Markdown block.
    //   // Only invalidate it when the effective last-wins language handlers change.
    //   const renderers = createMemo(
    //     () => Object.fromEntries(sources().flatMap((source) => Object.entries(source))),
    //     undefined,
    //     { equals: isShallowEqual },
    //   )
    //   return createMemo(() =>
    //     Object.keys(renderers()).length === 0 ? undefined : createMarkdownCodeBlockRenderer(renderers()),
    //   )
}
