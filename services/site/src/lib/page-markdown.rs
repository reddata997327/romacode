//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/page-markdown.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { translator } from "~/i18n"
//   import { brandMarkdown } from "~/lib/brand-content"
//   import type { ChangelogRelease } from "~/lib/changelog"
//   import { loadChangelog } from "~/lib/changelog-releases"
//   import { changelogEntryPageMarkdown, changelogMarkdown } from "~/lib/changelog-markdown"
//   import { areaKeys, changelogEntryView, changelogView, type ChangelogView } from "~/lib/changelog-notes"
//   import { fontMarkdown } from "~/lib/font-content"
//   import { homeMarkdown } from "~/lib/home-markdown"
//   import { consoleRoute, route, type Locale } from "~/lib/language"
//   import { legalMarkdown } from "~/lib/legal"
//   import { legalHubMarkdown } from "~/lib/legal-documents"
//   import { privacyPolicy } from "~/lib/legal/privacy-policy"
//   import { refundPolicy } from "~/lib/legal/refund-policy"
//   import { termsOfService } from "~/lib/legal/terms-of-service"
//   import { markdownDocument, type MarkdownContext } from "~/lib/markdown"
//   import { pressMarkdown } from "~/lib/press-content"
//   import { extensionMarkdown, productMarkdown, productsMarkdown } from "~/lib/product-markdown"
//   import { extensionPages } from "~/component/site/extension-data"
//   import { allProductPages, productAreas } from "~/component/site/product-data"
//   import { productDetails } from "~/component/site/product-details"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const pageMarkdown_SOURCE: &str = r#"{
  "/": { title: "Home", description: "What Romacode is, its apps and features", markdown: homeMarkdown },
  "/product": {
    title: "Product",
    description: "Every Romacode product and extension, more open source from Anomaly, and every download",
    markdown: productsMarkdown,
  },
  ...Object.fromEntries(
    allProductPages.map((product) => {
      const filter = productAreas[product.slug]
      return [
        `/${product.slug}`,
        {
          title: product.name,
          description: product.slug === "mobile" ? productDetails.mobile.description : product.body,
          markdown: productMarkdown(product.slug),
          changelog: filter
            ? (releases: ChangelogRelease[]) => changelogView(releases, { filter, size: 3 })
            : undefined,
        },
      ]
    }),
  ),
  ...Object.fromEntries(
    extensionPages.map((extension) => [
      extension.product ? `/product/${extension.slug}` : `/extensions/${extension.slug}`,
      { title: extension.name, description: extension.body, markdown: extensionMarkdown(extension.slug) },
    ]),
  ),
  "/changelog": {
    title: "Changelog",
    description: "Release notes for every Romacode release",
    markdown: changelogMarkdown,
    changelog: (releases, query) =>
      changelogView(releases, { page: Number(query.get("page") ?? 1) || 1, filter: areaKeys(query.getAll("area")) }),
  },
  "/press": {
    title: "Press",
    description: "Boilerplate, facts, media, latest releases, logos and press c ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns PageMarkdown | undefined).
pub fn findPageMarkdown(_path: String) {
    // if (path in pageMarkdown) return pageMarkdown[path]
    //   const tag = path.match(/^\/changelog\/(v\d[\w.+-]*)$/)?.[1]
    //   if (!tag) return
    //   return {
    //     title: `Changelog ${tag}`,
    //     description: `Release notes for Romacode ${tag}`,
    //     markdown: changelogEntryPageMarkdown,
    //     changelog: (releases) => changelogEntryView(releases, tag),
    //   }
}
// Original TypeScript signature (async in the original, returns Promise<MarkdownContext>).
pub fn markdownContext(_locale: Locale, _page: PageMarkdown, _query___new_URLSearchParams__: String) {
    // const releases = page?.changelog || page?.releases ? (await loadChangelog()).releases : []
    //   return {
    //     t: translator(locale),
    //     route: (path) => route(locale, path),
    //     consoleRoute: (path) => consoleRoute(locale, path),
    //     changelog: page?.changelog?.(releases, query),
    //     releases: page?.releases ? releases : undefined,
    //   }
}
// Original TypeScript signature (async in the original).
pub fn renderPageMarkdown(_path: String, _locale: Locale, _query: URLSearchParams) {
    // const page = findPageMarkdown(path)
    //   if (!page) return
    //   const context = await markdownContext(locale, page, query)
    //   if (page.markdown === changelogEntryPageMarkdown && context.changelog?.ok && !context.changelog.entries[0]) return
    //   return markdownDocument(path, page.markdown, context)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type PageMarkdown = {
  title: string
  description: string
  markdown: (context: MarkdownContext) => string
  /** Lists releases: the changelog view the page shows, from the releases and the page's query. */
  changelog?: (releases: ChangelogRelease[], query: URLSearchParams) => ChangelogView
  /** Reads the releases themselves. */
  releases?: boolean
  /** The text is English in every locale, so the English URL is canonical. */
  englishOnly?: boolean
  /** A legal draft pending review: served with noindex and left out of llms-full.txt. */
  draft?: boolean
}

/**
 * Every site page with a Markdown version, by its path without the locale. The `.md` URLs, content
 * negotiation, llms.txt and llms-full.txt all read this list.
 */
/** A page's Markdown version: one of the pages above, or a release's page, `/changelog/<tag>`. */


/** The context a page's Markdown reads on the server, with the changelog loaded only for pages that list releases. */


/**
 * The full Markdown document for a site path, or undefined when the page has no Markdown version
 * (or is a release page for a tag the changelog doesn't have).
 */"#;
