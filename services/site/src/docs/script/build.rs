//! Rust counterpart of the TypeScript module `romacode/services/site/src/docs/script/build.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { cp, mkdir, rm } from "node:fs/promises"
//   import path from "node:path"
//   import { parseArgs } from "node:util"
//   import { build } from "vite"
//   import solid from "vite-plugin-solid"
//   import { cssVariantsForProduction, devOnlyCss } from "../../../script/css-variants-plugin"
//   import { foldSettingsForProduction } from "../../../script/fold-settings"
//   import { config } from "../../config"
//   import { docsSets, latestDocs, v1Docs } from "../config"
//   import { docsLocaleHref, docsLocaleMarkdownHref } from "../lib/navigation"
//   import type {
//   import { docs } from "../vite"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Builds the docs into the site's built assets, after the site's `vite build` (script/build.ts):
// the docs' stylesheet, script and fonts, every page as HTML, every content page's Markdown twin,
// llms.txt and the sitemap, then the Pagefind search index. Then it checks every link between them,
// that the pages load nothing from outside /docs, and that no page takes the name of one of the docs'
// files (config.ts `files`).
//
// The pages render in a small server build of their own (render.tsx), outside the site's Worker
// bundle, which only serves the files (middleware.ts). Every deploy builds the same docs. On its own
// (CI, after `bun run generate`):
//
//   bun src/docs/script/build.ts [--out <dir>]












const args = parseArgs({ options: { out: { type: "string" } } })
const root = path.resolve(import.meta.dir, "../../..")
const output = path.resolve(root, args.values.out ?? ".output/public")
const cache = path.join(root, "node_modules/.cache/docs")
const alias = { "~": path.join(root, "src") }
const inputs = { stylesheet: "src/docs/styles/docs.css", script: "src/docs/client.ts" }
// llms.txt and the sitemap list github.com/reddata997327/romacode's URLs on dev.github.com/reddata997327/romacode too, as the pages' canonical links do:
// search engines must not take dev.github.com/reddata997327/romacode's for the real ones (src/lib/noindex.ts).
const site = new URL(config.baseUrl)
// Every set's pages load the latest docs' stylesheet, script and fonts.
const base = latestDocs.base

await rm(cache, { recursive: true, force: true })

// The stylesheet, script and fonts, hashed under /docs/_build (immutable in public/_headers).
await build({
  configFile: false,
  root,
  base,
  publicDir: false,
  logLevel: "warn",
  resolve: { alias },
  // The site's production CSS: the stylesheets for development tools empty, and only the settings
  // values production renders (the root's data-* attributes, DocsLayout.tsx).
  plugins: [devOnlyCss(), cssVariantsForProduction()],
  build: {
    outDir: path.join(cache, "client"),
    assetsDir: "_build",
    manifest: true,
    // The site's target (vite.config.ts): keeps light-dark() native; script/check-css-output.ts fails otherwise.
    cssTarget: ["chrome123", "edge123", "firefox120", "safari17.5"],
    rolldownOptions: { input: [inputs.script, inputs.stylesheet] },
  },
})
await cp(path.join(cache, "client/_build"), path.join(output, base, "_build"), { recursive: true })
const manifest: Record<string, { file: string; dynamicImports?: string[] }> = await Bun.file(
  path.join(cache, "client/.vite/manifest.json"),
).json()
const assets = {
  stylesheet: base + manifest[inputs.stylesheet].file,
  script: base + manifest[inputs.script].file,
}
await checkBudget()

await build({
  configFile: false,
  root,
  // Files the pages link from the server render (the fonts they preload) are emitted under
  // /docs/_build too, with the client build's names.
  base,
  logLevel: "warn",
  resolve: { alias },
  // Pages never hydrate, so no hydration markers. The site's components read their settings as
  // production does (script/fold-settings.ts).
  plugins: [foldSettingsForProduction(), docs(), solid({ ssr: true, solid: { hydratable: false } })],
  build: {
    ssr: "src/docs/render.tsx",
    outDir: path.join(cache, "render"),
    assetsDir: "_build",
    ssrEmitAssets: true,
    minify: false,
  },
  ssr: { noExternal: true },
})
const render = (await import(path.join(cache, "render/render.js"))) as {
  docsPageLocales: typeof docsPageLocales
  docsSlugs: typeof docsSlugs
  renderDocsPage: typeof renderDocsPage
  renderDocsMarkdown: typeof renderDocsMarkdown
  renderDocsSitemap: typeof renderDocsSitemap
  renderLlmsTxt: typeof renderLlmsTxt
  v1EnglishSection: typeof v1EnglishSection
}
// Every page in every language it is prerendered in: the latest docs' languages, and the V1 docs'
// own slugs (their languages are in the slug).
const pages = docsSets.flatMap((set) =>
  render.docsPageLocales[set.id].flatMap((locale) => render.docsSlugs[set.id].map((slug) => ({ set, slug, locale }))),
)

const write = (href: string, body: string) => Bun.write(path.join(output, href), body)
// Copy public assets before Bun.write can create the same output directories.
await Promise.all(
  docsSets.map((set) => cp(path.join(root, "public", set.base), path.join(output, set.base), { recursive: true })),
)
// The files the server render emitted that pages link (the fonts they preload and declare), beside the
// client build's; the render's own code stays in the cache.
const emitted = new Set<string>()
await Promise.all([
  ...pages.map(async ({ set, slug, locale }) => {
    const html = await render.renderDocsPage(set, slug, assets, locale)
    if (html === undefined) throw new Error(`docs: ${docsLocaleHref(slug, set, locale)} did not render`)
    for (const match of html.matchAll(/\/docs\/_build\/([^"')\s]+)/g)) emitted.add(match[1])
    await write(`${docsLocaleHref(slug, set, locale).replace(/\/?$/, "/")}index.html`, html)
    const markdown = await render.renderDocsMarkdown(set, slug, locale)
    if (markdown !== undefined) await write(docsLocaleMarkdownHref(slug, set, locale), markdown)
  }),
  write(`${base}llms.txt`, render.renderLlmsTxt(site)),
  write(`${v1Docs.base}llms.txt`, render.renderLlmsTxt(site, v1Docs, [await render.v1EnglishSection()])),
  // Only the latest docs are in the sitemap: the V1 docs are noindex. It lists each page's
  // translated languages too, with their alternates (lib/sitemap.ts).
  write(`${base}sitemap.xml`, await render.renderDocsSitemap(site)),
])

await Promise.all(
  [...emitted].map(async (file) => {
    const source = Bun.file(path.join(cache, "render/_build", file))
    if (await source.exists()) await Bun.write(path.join(output, base, "_build", file), source)
  }),
)

// One search index per set and language, beside that language's pages, so each searches only its
// own pages (and a fallback page's English text is in its language's index). The phone Contents bar
// repeats the page's"#;
