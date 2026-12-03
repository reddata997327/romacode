//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/changelog.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { query } from "@solidjs/router"
//   import { changelogEntryView, changelogView, type ChangelogView, type ReleaseNotes } from "~/lib/changelog-notes"
//   import { loadChangelog } from "~/lib/changelog-releases"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type HighlightMedia = String /* | { type: "video" */; // original: type HighlightMedia = | { type: "video"
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HighlightItem {
    pub title: String,
    pub description: String,
    pub shortDescription: Option<String>,
    pub media: HighlightMedia,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HighlightGroup {
    pub source: String,
    pub items: Vec<HighlightItem>,
}
pub type ChangelogRelease = String /* {
  tag: string
  name: string
  date: string
  url: string
  highlights: HighlightGroup[]
  sections: { title: string */; // original: type ChangelogRelease = {
  tag: string
  name: string
  date: string
  url: string
  highlights: HighlightGroup[]
  sections: { title: string
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChangelogData {
    pub ok: bool,
    pub stale: Option<bool>,
    pub releases: Vec<ChangelogRelease>,
}
pub const changelog_SOURCE: &str = r#"query(async () => {
  "use server"
  const result = await loadChangelog()
  return result.releases.slice(0, 20)
}, "changelog")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const changelogPage_SOURCE: &str = r#"query(async (page: number, filter: string[]): Promise<ChangelogView> => {
  "use server"
  const result = await loadChangelog()
  return changelogView(result.releases, { page, filter })
}, "changelog-page")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const changelogEntry_SOURCE: &str = r#"query(async (tag: string): Promise<ChangelogView> => {
  "use server"
  const result = await loadChangelog()
  return changelogEntryView(result.releases, tag, result.stale)
}, "changelog-entry")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const productChangelog_SOURCE: &str = r#"query(async (filter: string[]): Promise<ChangelogView> => {
  "use server"
  const result = await loadChangelog()
  return changelogView(result.releases, { filter, size: 3 })
}, "product-changelog")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Types and queries for pages. Loading the releases is server-only (lib/changelog-releases.ts): the
// queries read it only inside their server functions, so it stays out of the browser's bundle.

 src: string }
  | { type: "image"; src: string; width: string; height: string }

 items: string[] }[]
  notes: ReleaseNotes
}

/** The latest 20 releases as they come from GitHub, for pages that read them directly (the press kit). */
/** One page of the changelog, filtered to the area keys in `filter`. */
/** The entry for a release tag, with the entries before and after it. */
/** The newest few entries with notes in one product's areas, for its product page. */"#;
