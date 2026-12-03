//! Rust counterpart of the TypeScript module `romacode/services/site/src/docs/layouts/DocsLayout.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { For, Show, type JSX } from "solid-js"
//   import { DocsLockup, DocsSectionLinks, docsSectionName, type DocsVersion } from "~/component/site/docs-lockup"
//   import { DocsVersionNotice } from "~/component/site/docs-version-notice"
//   import { GitHubLink } from "~/component/site/github-link"
//   import { Chevron, NewTab, SearchIcon } from "~/component/site/icons"
//   import { interLatin } from "~/component/site/inter-fonts"
//   import { LogoIcon } from "~/component/site/marks"
//   import { Bracket } from "~/component/site/site-controls"
//   import { monoFontLatin } from "~/component/site/mono-fonts"
//   import { OnThisPage } from "~/component/site/on-this-page"
//   import { defaultRootAttributes, themeScript } from "~/component/site/preload-settings"
//   import { shareTags } from "~/component/share-meta"
//   import { config } from "~/config"
//   import { useI18n } from "~/context/i18n"
//   import type { I18n } from "~/context/i18n-context"
//   import { dir, parseLocale, route, tag, type Locale } from "~/lib/language"
//   import { ogImage } from "~/lib/og"
//   import { latestDocs, type DocsSet } from "../config"
//   import { DocsFooter } from "../components/DocsFooter"
//   import { DocsSearchDialog } from "../components/DocsSearchDialog"
//   import { DocsNav } from "../components/DocsSidebar"
//   import { docsCanonicalHref, docsHref, docsLocaleBase, docsLocaleHref, type DocsSection } from "../lib/navigation"
//   import type { V1Locale } from "../lib/v1-navigation"
//   import type { DocsHeading } from "../rehype-headings"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type DocsAssets = String /* { stylesheet: string */; // original: type DocsAssets = { stylesheet: string
pub type DocsVersions = String /* Record<DocsVersion, string> */; // original: type DocsVersions = Record<DocsVersion, string>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DocsV1 {
    pub locale: V1Locale,
    pub section: DocsSection,
    pub languages: Vec<String /* (V1Locale & { href: string }) */>,
    pub anchor: String /* (href: string) => string */,
}
// (translation of export `DocsLayout` fell back to source preservation: ';')
pub const DOCSLAYOUT_ORIGINAL: &str = r#"export function DocsLayout(props: {
  set: DocsSet
  title: string
  description?: string
  currentSlug: string
  headings: DocsHeading[]
  noindex?: boolean
  assets: DocsAssets
  /** The latest docs' page language, and whether its content is translated here (else English with a notice). */
  locale: Locale
  translated: boolean
  /** The page's head languages, English and each current translation, itself included (render.tsx). */
  alternates: readonly Locale[]
  /** The current section in the page's language (render.tsx). */
  section: DocsSection
  /** The page's source file from the repository root, for "Edit this page";"#;

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The URLs of the docs' stylesheet (styles/docs.css) and browser script (client.ts). */
 script: string }

/** The page in each docs version, for the lockup's versions and the V1 notice (render.tsx). */
/**
 * A V1 page's language, its section in that language, the page in every language, and where its
 * links' anchors are on the pages they go to (render.tsx).
 */
// Before first paint, inside the site root: the saved theme, as on the site (preload-settings.ts),
// after taking over a choice saved by the docs before they shared the site's theme ("docs-theme").
const themeMigration = `try{const o=localStorage.getItem("docs-theme");if(o){if(!localStorage.getItem("romacode-theme")&&(o==="light"||o==="dark"))localStorage.setItem("romacode-theme",o);localStorage.removeItem("docs-theme")}}catch{}`

// Pages load as plain documents (no client router). The browser prerenders a docs link in the
// page's language once the pointer rests on it, and docs.css turns on cross-document view
// transitions, so a click shows the next page at once, without a blank frame.
const speculationRules = (base: string) =>
  JSON.stringify({ prerender: [{ where: { href_matches: `${base}*` }, eagerness: "moderate" }] })

/**
 * A docs page in the site's docs layout (site.css `[data-layout="docs"]`): the logo and the section
 * lockup over the section's nav on the left, the article, and search over the Contents rail on the
 * right, all on the site's root attributes as production renders them. Below 960px the top bar, the
 * section menu and the Contents bar take over. Everything interactive works through client.ts.
 */
 generated pages have none. */
  source?: string
  /** The page's Markdown twin; generated pages have none. */
  markdown?: string
  versions?: DocsVersions
  v1?: DocsV1
  children: JSX.Element
}) {
  const i18n = useI18n()
  const section = props.section
  // Pagination stays in the set.
  const pages = section.groups.flatMap((group) => group.items.filter((item) => !item.href))
  const at = pages.findIndex((item) => item.slug === props.currentSlug)
  const previous = at > 0 ? pages[at - 1] : undefined
  const next = at >= 0 ? pages[at + 1] : undefined
  const current = pages[at]
  const description = props.description ?? `${props.title} documentation for Romacode.`
  const title = `${props.title} | Romacode${props.set.id === "v1" ? " V1" : ""}`
  const locale = props.locale
  const docsBase = docsLocaleBase(locale, props.set)
  const canonical = new URL(docsCanonicalHref(props.currentSlug, props.set, locale, props.translated), config.baseUrl)
    .href
  // render.tsx passes the sitemap's set: English and every current translation, itself included.
  // A fallback page lists only English, as it canonicalises there (sitemap.ts).
  const alternates = props.set.id === "latest" ? props.alternates : []
  const sectionHrefs = {
    Docs: docsLocaleHref("index", latestDocs, locale),
    CLI: docsLocaleHref("cli", latestDocs, locale),
    Build: docsLocaleHref("build", latestDocs, locale),
    API: docsLocaleHref("api", latestDocs, locale),
    Console: docsLocaleHref("console", latestDocs, locale),
  }
  const contents = props.headings
    .filter((heading) => heading.depth === 2 || heading.depth === 3)
    .map((heading) => ({ id: heading.slug, title: heading.text, level: heading.depth as 2 | 3 }))
  const logo = () => (
    <a
      href={locale === "en" ? "/" : `/${locale}`}
      data-slot="logo"
      data-variant="icon"
      data-nav-logo
      aria-haspopup="menu"
      aria-expanded="false"
      aria-label={i18n.t("nav.logoHome")}
      title={i18n.t("nav.logoHome")}
    >
      <LogoIcon />
    </a>
  )

  return (
    <html
      lang={props.v1 ? (props.v1.locale.lang ?? (props.v1.locale.path || "en")) : tag(locale)}
      dir={props.v1 ? (props.v1.locale.path === "ar" ? "rtl" : "ltr") : dir(locale)}
    >
      <head>
        <meta charset="utf-8" />
        <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover" />
        <meta name="description" content={description} />
        <Show when={props.noindex || props.set.noindex}>
          <meta name="robots" content="noindex" />
        </Show>
        <meta name="theme-color" media="(prefers-color-scheme: light)" content="#fbfbfb" />
        <meta name="theme-color" media="(prefers-color-scheme: dark)" content="#0c0c0c" />
        <meta name="color-scheme" content="light dark" />
        <script type="speculationrules" innerHTML={speculationRules(docsBase)} />
        <link rel="canonical" href={canonical} />
        <link rel="icon" type="image/svg+xml" href={`${latestDocs.base}favicon.svg`} />
        <For each={alternates}>
          {(alternate) => (
            <link
              rel="alternate"
              hreflang={tag(alternate)}
              href={new URL(docsLocaleHref(props.currentSlug, props.set, alternate), config.baseUrl).href}
            />
          )}
        </For>
        <Show when={props.set.id === "latest" && !props.noindex}>
          <link
            rel="alternate"
            hreflang="x-default"
            href={new URL(docsHref(props.currentSlug, props.set), config.baseUrl).href}
          />
        </Show>
        <Show when={props.markdown}>{(href) => <link rel="alternate" type="text/markdown" href={href()} />}</Show>
        <title>{title}</title>
        {/* The link preview: OG Studio's /docs card (image and video) in English, with the page's title and description. */}
        <For
          each={shareTags({
            title,
            description,
            image: ogImage("/docs"),
            locale,
            englishOnly: props.set.id === "v1",
          })}
        >
          {(meta) => <meta {...meta} />}
        </For>
        <link rel="preload" href={interLatin} as="font" type="font/woff2" crossorigin="anonymous" />
        <link rel="preload" href={monoFontLatin} as="font" type="font/woff2" crossorigin="anonymous" />
        <link rel="stylesheet" hre"#;
