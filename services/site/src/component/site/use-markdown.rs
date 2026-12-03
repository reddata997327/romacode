//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/use-markdown.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { useI18n } from "~/context/i18n"
//   import { useLanguage } from "~/context/language"
//   import type { ChangelogRelease } from "~/lib/changelog"
//   import type { ChangelogView } from "~/lib/changelog-notes"
//   import { markdownDocument, markdownPath, type MarkdownContext } from "~/lib/markdown"
//   import type { MarkdownPages } from "./markdown-pages"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn markdownPagesLoaded() {
    // return loaded
}
pub fn loadMarkdownPages() {
    // loading ??= import("./markdown-pages").then((module) => (loaded = module.markdownPages))
    //   return loading
}
pub fn useMarkdown(_path: String, _page: String /* (context: MarkdownContext, pages: MarkdownPages) => string */, _data: String /* MarkdownData = {} */) {
    // const language = useLanguage()
    //   const context = useMarkdownContext(data)
    //   return {
    //     href: language.route(markdownPath(path)),
    //     source: (pages: MarkdownPages) => markdownDocument(path, (context) => page(context, pages), context()),
    //   }
}
pub fn useMarkdownSource(_path: String, _page: String /* (context: MarkdownContext) => string */, _data: String /* MarkdownData = {} */) {
    // const context = useMarkdownContext(data)
    //   return () => markdownDocument(path, page, context())
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type MarkdownData = { changelog?: () => ChangelogView | undefined; releases?: () => ChangelogRelease[] }



let loaded: MarkdownPages | undefined
let loading: Promise<MarkdownPages> | undefined

/** The Markdown view's chunk once it has loaded, so later pages show the view without waiting. */


/** Loads the Markdown view's chunk (markdown-pages.ts) once. */


/**
 * The layout's `markdown` prop for a page: its `.md` URL and the same document that URL serves,
 * built from the Markdown view's chunk once it has loaded. `path` is the page's site path without
 * the locale; `page` builds the page's Markdown, from the chunk's generators or its own; `data` feeds
 * pages that list releases: the changelog view they show, or the releases themselves.
 */


/** A page's Markdown document right away, from a generator the page already has (the brand rules button). */


function useMarkdownContext(data: MarkdownData) {
  const i18n = useI18n()
  const language = useLanguage()
  return (): MarkdownContext => ({
    t: i18n.t,
    route: language.route,
    consoleRoute: language.consoleRoute,
    changelog: data.changelog?.(),
    releases: data.releases?.(),
  })
}"#;
