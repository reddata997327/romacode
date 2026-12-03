//! Rust counterpart of the TypeScript module `romacode/services/site/script/check-worker-start.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "node:path"
//   import { readBuildOutput } from "@cloudflare/build-output-utils"
//   import { Miniflare, Response } from "miniflare"
//   import { stageHeaders } from "../src/lib/noindex"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Starts the built Worker (the Build Output Specification tree script/build.ts wrote) in workerd
// through Miniflare, the runtime `cf` itself uses, and requests a few pages. Fails when the Worker
// doesn't start or a page answers wrongly, so a bundle that only breaks at startup can't reach a deploy:
// the build, the bundle checks and `cf deploy --dry-run` all passed on 5 Nov for a build whose server
// chunk had split in two (_ssr/ssr.mjs and ssr2.mjs) and that workerd refused to load ("Export
// 'ssr_exports' is not defined").
//
// No secrets and no network: every outbound fetch gets a 503, the way a GitHub or status outage looks,
// and the site falls back to its build-time snapshot as it does in production; `request.cf` uses
// Miniflare's built-in values instead of downloading them.
//
//   bun ./script/check-worker-start.ts




const root = path.resolve(import.meta.dir, "..")
// Pages with a status must answer exactly that, others anything but a 5xx; a redirect must go to its
// location. The docs page is asked for as a browser asks and, at a second URL, as an agent asks (its
// Markdown twin, src/docs/middleware.ts). The docs' old /v2 address and a V1 docs path redirect. The
// last three are files the Worker serves, or the assets layer before it (_headers). Every answer
// carries the stage's headers (src/lib/noindex.ts): dev's noindex, none in production. The V1 docs'
// pages are noindex in both. Every page must come back as plain HTML (src/static/render.tsx): no
// hydration keys or markers, no serialized data, and one module script, the static pages' own; the
// not-found page too, in any language, and for the development tools' addresses (/devices).
const pages: {
  path: string
  status?: number
  accept?: string
  location?: string
  noindex?: boolean
  static?: boolean
}[] = [
  { path: "/", status: 200, static: true },
  { path: "/legal", status: 200, static: true },
  { path: "/ja/legal/privacy-policy", status: 200, static: true },
  { path: "/brand", status: 200, static: true },
  { path: "/ar/press", status: 200, static: true },
  { path: "/changelog", status: 200, static: true },
  { path: "/ja", status: 200, static: true },
  { path: "/desktop", status: 200, static: true },
  { path: "/ar/product", status: 200, static: true },
  { path: "/font", status: 200, static: true },
  { path: "/check-worker-start-404", status: 404, static: true },
  { path: "/ja/check-worker-start-404", status: 404, static: true },
  { path: "/devices", status: 404, static: true },
  { path: "/docs/", status: 200 },
  { path: "/docs/config/", status: 200, accept: "text/markdown" },
  { path: "/zh/docs/", status: 200 },
  { path: "/zh/docs/config/", status: 200, accept: "text/markdown" },
  { path: "/ar/docs/", status: 200 },
  { path: "/en/docs/", status: 301, location: "/docs/" },
  { path: "/zh/v1/docs/ide/", status: 301, location: "/v1/docs/ide/" },
  { path: "/v2/docs/config/", status: 301, location: "/docs/config/" },
  { path: "/docs/ja/", status: 302, location: "/v1/docs/ja/" },
  { path: "/v1/docs/ja/", status: 200, noindex: true },
  { path: "/v1/docs/ar/config/", status: 200, noindex: true },
  { path: "/v1/docs/config/", status: 200, accept: "text/markdown", noindex: true },
  { path: "/v1/docs/zh/config/", status: 301, location: "/v1/docs/zh-cn/config/" },
  { path: "/v1/docs/s/abc123", status: 301, location: "https://opncd.ai/share/abc123" },
  { path: "/robots.txt", status: 200 },
  { path: "/docs/llms.txt", status: 200 },
  { path: "/favicon.svg", status: 200 },
]

const started = performance.now()
const worker = (await readBuildOutput(root)).workers.default
const config = worker.config
if (!worker.bundleDir || !config.manifest) throw new Error("check-worker-start: the Build Output has no Worker bundle")
const bundle = worker.bundleDir
const modules = Object.fromEntries(
  await Promise.all(
    Object.entries(config.manifest.modules).map(async ([name, module]) => {
      const file = Bun.file(path.join(bundle, name))
      const contents = module.type === "esm" || module.type === "cjs" ? await file.text() : await file.bytes()
      return [name, { type: module.type, contents }] as const
    }),
  ),
)
// The site binds its assets and text values only; another kind of binding needs emulating here first.
const env = Object.fromEntries(
  Object.entries(config.env ?? {}).map(([name, binding]) => {
    if (binding.type === "text") return [name, { type: "text" as const, value: binding.value }]
    if (binding.type === "assets") return [name, { type: "assets" as const }]
    throw new Error(`check-worker-start: the ${binding.type} binding ${name} is not emulated`)
  }),
)

const stage = env.STAGE?.type === "text" && env.STAGE.value === "production" ? "production" : "dev"
const robots = new Headers(stageHeaders(stage)).get("x-robots-tag") ?? undefined

const errors: string[] = []
let offline = 0
const miniflare = new Miniflare({
  cf: false,
  handleUncaughtError: (error) => errors.push(error.message),
  workers: [
    {
      config: {
        name: config.name,
        compatibilityDate: config.compatibilityDate,
        compatibilityFlags: config.compatibilityFlags,
        // Its routes are for the real zone; here it answers every request.
        triggers: [{ type: "fetch", pattern: "*/*" }],
        env,
        manifest: { mainModule: config.manifest.mainModule, modules },
        ...(worker.assetsDir ? { assets: { ...config.assets, directory: worker.assetsDir } } : {}),
      },
      dev: {
        outboundService: {
          type: "fetcher",
          handler: () => (offline++, new Response("offline", { status: 503 })),
        },
      },
    },
  ],
})

// Requests go to the local server's own address: Miniflare's dispatchFetch uses undici, whose
// dispatcher Bun's fetch ignores, so under Bun it would send them to the real host instead.
const results = await Promise.resolve()
  .then(() => miniflare.ready)
  .then(async (url) => {
    const answers = []
    for (co"#;
