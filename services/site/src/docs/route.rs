//! Rust counterpart of the TypeScript module `romacode/services/site/src/docs/route.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { fromPathname, strip, type Locale } from "~/lib/language"
//   import { docsSets, latestDocs, v1Docs, type DocsSet } from "./config"
//   import { docsHref, docsLocaleHref, docsMarkdownHref } from "./lib/navigation"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn docsRoute(_url: URL, _accept: String, _slugs: String /* Record<DocsSet["id"] */, _readonly_string___: String) {
    // const locale = fromPathname(url.pathname)
    //   const pathname = locale ? strip(url.pathname) : url.pathname
    //   const set = docsSets.find((set) => `${pathname.replace(/\.md$/, "")}/`.startsWith(set.base))
    //   if (!set) return
    //   // The V1 docs keep their own addresses: a locale prefix belongs to the site, not to them
    //   // (middleware.ts strips it and redirects).
    //   if (locale && set.id !== "latest") return
    //   // English has no prefix: /en/docs/... is the same page at /docs/....
    //   if (locale === "en") return redirect(`${pathname}${url.search}`, 301)
    //   const pageLocale: Locale = locale ?? "en"
    //
    //   // Agents try a page's URL plus .md first, which for the intro is /docs.md.
    //   const path =
    //     pathname === `${set.base.slice(0, -1)}.md`
    //       ? `${set.base}index.md`.slice(set.base.length - 1)
    //       : pathname.slice(set.base.length - 1)
    //   if (set.files.includes(path.split("/")[1] ?? "")) return { type: "file" as const, set, path }
    //
    //   const file = path.endsWith(".md")
    //   const page = file ? path.slice(0, -3) : path
    //   const slug = page.replace(/^\/|\/$/g, "") || "index"
    //   if (set.id === "v1" && !slugs.v1.includes(slug)) return v1Fallback(slug, file, url.search)
    //   const target = moved.get(slug)
    //   if (target) return redirect(docsLocaleHref(target, latestDocs, pageLocale), 301)
    //   if (!slugs[set.id].includes(slug))
    //     return redirect(v1Address(pageLocale, slug, file, path.endsWith("/"), url.search), 302)
    //   const canonical = docsLocaleHref(slug, set, pageLocale)
    //   if (!file && path.endsWith("/") && !canonical.endsWith("/")) return redirect(canonical, 307)
    //   // The API reference has no Markdown twin.
    //   const twin = slug !== "api"
    //   const markdown = file || (twin && (accept.includes("text/markdown") || accept.includes("text/x-markdown")))
    //   if (markdown && !twin) return { type: "missing" as const }
    //   return { type: "page" as const, set, slug, locale: pageLocale, markdown, twin }
    // }
    //
    // // The latest docs' languages in the V1 docs' folders, where their names differ.
    // const v1Locales: Partial<Record<Locale, string>> = { zh: "zh-cn", zht: "zh-tw", br: "pt-br", no: "nb" }
    //
    // /** A missing page's address on the V1 docs, in the same language when they have it. * /
    // function v1Address(locale: Locale, slug: string, file: boolean, slash: boolean, search: string) {
    //   const language = v1Locales[locale] ?? (v1Docs.locales!.includes(locale) ? locale : undefined)
    //   const path = `${v1Docs.base}${language ? `${language}/` : ""}${slug}`
    //   return `${path}${file ? ".md" : slash ? "/" : ""}${search}`
    // }
    //
    // /**
    //  * docs.github.com/reddata997327/romacode (and docs.dev.github.com/reddata997327/romacode) served the V1 docs from their own app, under /docs and
    //  * at its root: every address there is the same path under /docs here, permanently, which takes it to
    //  * its V2 page or on to the V1 docs as for any other /docs path.
    //  * /
    // export function docsHostRedirect(url: URL) {
    //   if (!url.hostname.startsWith("docs.")) return
    //   const path = url.pathname.replace(/^\/docs(?=\/|$)/, "") || "/"
    //   return `https://${url.hostname.slice("docs.".length)}${latestDocs.base.slice(0, -1)}${path}${url.search}`
    // }
    //
    // // Pages that moved, by slug: V2's own move, V1's Go and Zen pages, which became Console pages, and
    // // V1 pages whose V2 page has another address.
    // const moved = new Map([
    //   ["console/inference", "console/api/inference"],
    // // ... (truncated 41 lines)
}
pub fn docsHostRedirect(_url: URL) {
    // if (!url.hostname.startsWith("docs.")) return
    //   const path = url.pathname.replace(/^\/docs(?=\/|$)/, "") || "/"
    //   return `https://${url.hostname.slice("docs.".length)}${latestDocs.base.slice(0, -1)}${path}${url.search}`
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * What a request under a docs set's base gets, given each set's page slugs (`virtual:docs-pages`, the
 * list the build prerenders): one of the set's own files, a page or its Markdown twin, or a redirect.
 * The latest docs take the site's locale prefix (`/zh/docs/config/`); English has none, and its
 * prefixed address redirects there. The V1 docs never take one: their slugs carry their own
 * languages (/v1/docs/ja/config/).
 *
 * Any /docs path that isn't a page here was a V1 docs page, which may have had another language
 * (/docs/ja/...), so it goes to the same path on the V1 docs, temporarily, because V2 may add the
 * page later. Under a locale prefix the V1 address uses that language too (`/zh/docs/old` →
 * /v1/docs/zh-cn/old). Undefined outside the docs.
 */"#;
