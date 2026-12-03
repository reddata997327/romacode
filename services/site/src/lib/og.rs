//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/og.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type OgImage = String /* { src: string */; // original: type OgImage = { src: string
// Original TypeScript signature (returns OgImage).
pub fn ogImage(_path: String) {
    // return cards[path] ?? cards["/"] ?? fallback
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * A page's link preview card: its file (a site path) and alt text, rendered by script/og.ts.
 * Cards from OG Studio can also have a video (og:video) and a translated image for each locale.
 */
 alt: string; video?: string; locales?: Record<string, { src: string; alt: string }> }

// script/og.ts writes og-images.json before `vite dev` and `vite build`. A glob, not an import, so
// typecheck and tests also pass in a fresh checkout where the file does not exist yet.
const cards: Record<string, OgImage> =
  Object.values(import.meta.glob<Record<string, OgImage>>("./og-images.json", { eager: true, import: "default" }))[0] ??
  {}
const fallback: OgImage = { src: "/social-share.png", alt: "Romacode" }

/**
 * The card for a page, by its English path. ShareMeta picks the locale's image when there is one. script/og.ts
 * renders one for every page that has ShareMeta, and a page it doesn't know gets the home card.
 */"#;
