//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/markdown-pages.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { changelogEntryPageMarkdown, changelogMarkdown } from "~/lib/changelog-markdown"
//   import { domMarkdown } from "~/lib/dom-markdown"
//   import { homeMarkdown } from "~/lib/home-markdown"
//   import { extensionMarkdown, productMarkdown, productsMarkdown } from "~/lib/product-markdown"
//   import { MarkdownView } from "./markdown-view"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const markdownPages_SOURCE: &str = r#"{
  MarkdownView,
  domMarkdown,
  homeMarkdown,
  productMarkdown,
  productsMarkdown,
  extensionMarkdown,
  changelogMarkdown,
  changelogEntryPageMarkdown,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type MarkdownPages = String /* typeof markdownPages */; // original: type MarkdownPages = typeof markdownPages

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The in-page Markdown view and the page Markdown only it needs, in one chunk that loads the first
 * time the view is wanted (use-markdown.ts). Pages whose Markdown is built from content they render
 * anyway (brand, press, font, legal) keep their generators.
 */"#;
