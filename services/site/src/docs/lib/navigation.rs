//! Rust counterpart of the TypeScript module `romacode/services/site/src/docs/lib/navigation.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { LOCALES, type Locale } from "../../lib/language"
//   import type { DocsSet } from "../config"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DocsNavItem {
    pub title: String,
    pub slug: String,
    pub href: Option<String>,
}
pub type DocsNavLabel = String /* | "nav.docs"
  | "docs.section.build"
  | "docs.nav.configure"
  | "docs.nav.plugins"
  | "docs.nav.client"
  | "docs.nav.workspace"
  | "docs.nav.console" */; // original: type DocsNavLabel = | "nav.docs"
  | "docs.section.build"
  | "docs.nav.configure"
  | "docs.nav.plugins"
  | "docs.nav.client"
  | "docs.nav.workspace"
  | "docs.nav.console"
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DocsNavGroup {
    pub title: Option<String>,
    pub titleKey: Option<DocsNavLabel>,
    pub items: Vec<DocsNavItem>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DocsSection {
    pub key: String /* "docs" | "cli" | "build" | "api" | "console" */,
    pub title: String,
    pub titleKey: Option<DocsNavLabel>,
    pub landingSlug: String,
    pub groups: Vec<DocsNavGroup>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DocsSectionsItem {
    pub key: String,
    pub title: String,
    pub titleKey: String,
    pub landingSlug: String,
    pub groups: String,
}

pub fn docsSections() -> Vec<DocsSectionsItem> {
    vec![
        DocsSectionsItem { key: "docs", title: "Docs", titleKey: "nav.docs", landingSlug: "index", groups: "[{\"items\": [{\"title\": \"Intro\", \"slug\": \"index\"}, {\"title\": \"Config\", \"slug\": \"config\"}, {\"title\": \"Migrate from V1\", \"slug\": \"migrate-v1\"}, {\"title\": \"Enterprise\", \"slug\": \"enterprise\"}, {\"title\": \"Troubleshooting\", \"slug\": \"troubleshooting\"}]}, {\"title\": \"Configure\", \"titleKey\": \"docs.nav.configure\", \"items\": [{\"title\": \"Agents\", \"slug\": \"agents\"}, {\"title\": \"Models\", \"slug\": \"models\"}, {\"title\": \"Skills\", \"slug\": \"skills\"}, {\"title\": \"Themes\", \"slug\": \"themes\"}, {\"title\": \"Commands\", \"slug\": \"commands\"}, {\"title\": \"Plugins\", \"slug\": \"plugins\"}, {\"title\": \"Providers\", \"slug\": \"providers\"}, {\"title\": \"Web search\", \"slug\": \"websearch\"}, {\"title\": \"Network\", \"slug\": \"network\"}, {\"title\": \"Snapshots\", \"slug\": \"snapshots\"}, {\"title\": \"Compaction\", \"slug\": \"compaction\"}, {\"title\": \"Formatters\", \"slug\": \"formatters\"}, {\"title\": \"References\", \"slug\": \"references\"}, {\"title\": \"Attachments\", \"slug\": \"attachments\"}, {\"title\": \"Tools\", \"slug\": \"tools\"}, {\"title\": \"MCP servers\", \"slug\": \"mcp-servers\"}, {\"title\": \"Permissions\", \"slug\": \"permissions\"}, {\"title\": \"Policies\", \"slug\": \"policies\"}, {\"title\": \"Instructions\", \"slug\": \"instructions\"}, {\"title\": \"Warming\", \"slug\": \"warming\"}]}]" },
        DocsSectionsItem { key: "cli", title: "CLI", titleKey: "", landingSlug: "cli", groups: "[{\"items\": [{\"title\": \"Intro\", \"slug\": \"cli\"}, {\"title\": \"TUI\", \"slug\": \"cli/tui\"}, {\"title\": \"Settings\", \"slug\": \"cli/config\"}, {\"title\": \"Web\", \"slug\": \"cli/web\"}, {\"title\": \"Providers\", \"slug\": \"cli/providers\"}, {\"title\": \"Commands\", \"slug\": \"cli/commands\"}, {\"title\": \"ACP\", \"slug\": \"cli/acp\"}, {\"title\": \"Theme\", \"slug\": \"cli/theme\"}, {\"title\": \"Plugins\", \"slug\": \"cli/plugins\"}, {\"title\": \"Keybinds\", \"slug\": \"cli/keybinds\"}]}]" },
        DocsSectionsItem { key: "build", title: "Build", titleKey: "docs.section.build", landingSlug: "build", groups: "[{\"items\": [{\"title\": \"Intro\", \"slug\": \"build\"}]}, {\"title\": \"Plugins\", \"titleKey\": \"docs.nav.plugins\", \"items\": [{\"title\": \"Overview\", \"slug\": \"build/plugins\"}, {\"title\": \"Server\", \"slug\": \"build/plugins/server\"}, {\"title\": \"TUI\", \"slug\": \"build/plugins/cli\"}, {\"title\": \"GUI\", \"slug\": \"build/plugins/gui\"}, {\"title\": \"RPC\", \"slug\": \"build/plugins/rpc\"}, {\"title\": \"Migrate from V1\", \"slug\": \"build/plugins/migrate-v1\"}]}, {\"title\": \"Client\", \"titleKey\": \"docs.nav.client\", \"items\": [{\"title\": \"JavaScript\", \"slug\": \"build/client\"}]}, {\"title\": \"SDK\", \"items\": [{\"title\": \"Overview\", \"slug\": \"build/sdk\"}, {\"title\": \"Cloudflare\", \"slug\": \"build/sdk/cloudflare\"}]}, {\"title\": \"Effect\", \"items\": [{\"title\": \"Plugins\", \"slug\": \"build/plugins/effect\"}, {\"title\": \"RPC\", \"slug\": \"build/plugins/effect/rpc\"}, {\"title\": \"Client\", \"slug\": \"build/client/effect\"}, {\"title\": \"SDK\", \"slug\": \"build/sdk/effect\"}]}]" },
        DocsSectionsItem { key: "api", title: "API", titleKey: "", landingSlug: "api", groups: "[{\"title\": \"API\", \"items\": [{\"title\": \"Overview\", \"slug\": \"api\"}]}]" },
        DocsSectionsItem { key: "console", title: "Console", titleKey: "docs.nav.console", landingSlug: "console", groups: "[{\"items\": [{\"title\": \"Intro\", \"slug\": \"console\"}, {\"title\": \"Models\", \"slug\": \"console/models\"}, {\"title\": \"Providers\", \"slug\": \"console/providers\"}, {\"title\": \"Web search\", \"slug\": \"console/websearch\"}, {\"title\": \"Go\", \"slug\": \"console/go\"}]}, {\"title\": \"Workspace\", \"titleKey\": \"docs.nav.workspace\", \"items\": [{\"title\": \"Basics\", \"slug\": \"console/workspaces\"}, {\"title\": \"Members\", \"slug\": \"console/members\"}, {\"title\": \"SSO\", \"slug\": \"console/sso\"}, {\"title\": \"SCIM\", \"slug\": \"console/scim\"}, {\"title\": \"Budgets\", \"slug\": \"console/budgets\"}, {\"title\": \"Billing\", \"slug\": \"console/billing\"}]}, {\"title\": \"API\", \"items\": [{\"title\": \"Overview\", \"slug\": \"console/api\"}, {\"title\": \"Models\", \"slug\": \"console/api/models\"}, {\"title\": \"Inference\", \"slug\": \"console/api/inference\"}, {\"title\": \"Providers\", \"slug\": \"console/api/providers\"}, {\"title\": \"Usage export\", \"slug\": \"console/api/usage-export\"}]}, {\"title\": \"Harnesses\", \"items\": [{\"title\": \"Overview\", \"slug\": \"console/harnesses\"}, {\"title\": \"Claude Code\", \"slug\": \"console/harnesses/claude-code\"}, {\"title\": \"Codex\", \"slug\": \"console/harnesses/codex\"}, {\"title\": \"Hermes\", \"slug\": \"console/harnesses/hermes\"}, {\"title\": \"OpenClaw\", \"slug\": \"console/harnesses/openclaw\"}, {\"title\": \"Pi\", \"slug\": \"console/harnesses/pi\"}, {\"title\": \"Raycast\", \"slug\": \"console/harnesses/raycast\"}]}]" },
    ]
}
pub fn docsHref(_slug: String, _set: DocsSet) {
    // const path = slug === "index" ? "" : `${slug.replace(/\/index$/, "")}${assetSlugs.has(slug) ? "" : "/"}`
    //   return `${set.base}${path}`
}
pub fn docsMarkdownHref(_slug: String, _set: DocsSet) {
    // return slug === "index" ? `${set.base}index.md` : `${docsHref(slug, set).replace(/\/$/, "")}.md`
}
pub fn docsLocaleBase(_locale: Locale, _set: DocsSet) {
    // return locale === "en" ? set.base : `/${locale}${set.base}`
}
pub fn docsLocaleHref(_slug: String, _set: DocsSet, _locale: Locale) {
    // return locale === "en" ? docsHref(slug, set) : `/${locale}${docsHref(slug, set)}`
}
pub fn docsLocaleMarkdownHref(_slug: String, _set: DocsSet, _locale: Locale) {
    // return locale === "en" ? docsMarkdownHref(slug, set) : `/${locale}${docsMarkdownHref(slug, set)}`
}
pub fn docsPagefindHref(_set: DocsSet, _locale: Locale) {
    // return `${docsLocaleBase(locale, set)}pagefind/pagefind.js`
}
pub fn docsLanguageAlternates(_translated: Vec<String /* readonly Locale */>) {
    // return LOCALES.filter((locale) => locale === "en" || translated.includes(locale))
}
pub fn docsAlternates(_slug: String, _translated: String /* ReadonlyMap<string */, _readonly_Locale___: String) {
    // return docsLanguageAlternates(translated.get(slug) ?? [])
}
pub fn docsCanonicalHref(_slug: String, _set: DocsSet, _locale: Locale, _translated: bool) {
    // if (locale === "en" || translated) return docsLocaleHref(slug, set, locale)
    //   return docsHref(slug, set)
}
pub fn docsTranslation(_file: String) {
    // const [first, ...rest] = file.split("/")
    //   if (!rest.length || !(LOCALES as readonly string[]).includes(first)) return
    //   return { locale: first as Locale, slug: docsSlug(rest.join("/")) }
}
pub fn docsSlug(_file: String) {
    // const slug = file.replace(/\.mdx$/, "")
    //   return slug === "index" ? slug : slug.replace(/\/index$/, "")
}
pub fn getDocsSection(_slug: String) {
    // return (
    //     docsSections.find((section) => section.groups.some((group) => group.items.some((item) => item.slug === slug))) ??
    //     docsSections[0]
    //   )
}
// Original TypeScript signature (returns DocsSection).
pub fn docsSectionTitles(_section: DocsSection, _titles: String /* ReadonlyMap<string */, _string_: String, _label: String /* (key: DocsNavLabel) => string */) {
    // return {
    //     ...section,
    //     title: section.titleKey ? label(section.titleKey) : section.title,
    //     groups: section.groups.map((group) => ({
    //       ...group,
    //       title: group.titleKey ? label(group.titleKey) : group.title,
    //       items: group.items.map((item) => ({ ...item, title: titles.get(item.slug) ?? item.title })),
    //     })),
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Relative, not ~: vite.config.ts imports this module before the site's aliases exist.


directs to them (middleware.ts).
const assetSlugs = new Set(["api"])



/**
 * The Markdown twin of a docs page: its URL without the trailing slash, plus `.md`. The intro's is
 * `/docs/index.md`, so it stays under the docs' prefix (middleware.ts also answers `/docs.md`).
 */


/** A page's URL in one of the latest docs' languages: English keeps the set's base, the rest take `/<locale>`. */


/** A page's URL in a language, for its language alternates and the language picker. */


/** A page's Markdown twin in a language. */


/** The search index a page loads: each language has its own, beside its pages (script/build.ts). */


/**
 * The languages a page is available in: English always, plus the languages it has a current
 * translation in, in the site's order. A page's head and the sitemap both use this, so they list
 * the same set (the page itself included).
 */


/** The languages a page is available in, by its translated languages. */


/**
 * A page's canonical URL: its own address when it is translated (or English), and the English page's
 * when that language only has the fallback (translated pages reuse the English page's headings, so the
 * fallback is the same content in another chrome). Its hreflang alternates list only the languages
 * with a translation, so a fallback page never competes with the English one.
 */


/**
 * Where a file under the latest docs' `content/` is: its translated language and English slug, or
 * undefined for an English page. Translations live in `content/<locale>/<same path>.mdx`.
 */


/** A content file's slug: its path under content/ without `.mdx` or a trailing `/index`. */




/**
 * A section in a page's language: its UI labels from the dictionary (`docs.nav.*`) and its page
 * titles from `titles`, a translated page's own frontmatter title by slug. A page without a current
 * translation has no entry, so the English navigation title stays (as do pages in another set).
 */"#;
