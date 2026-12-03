//! Rust counterpart of the TypeScript module `romacode/services/site/src/routes/stylesheet/[file].rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { APIEvent } from "@solidjs/start/server"
//   import { assets } from "#resource"
//   import { edgeCache } from "~/lib/edge-cache"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (async in the original).
pub fn GET(_event: APIEvent) {
    // const url = new URL(event.request.url)
    //   const file = url.pathname.slice("/stylesheet/".length)
    //   if (!file.endsWith(".css")) return new Response("Not found", { status: 404 })
    //   const names: string[] = file.slice(0, -4).split("~")
    //   if (!names.length || names.length > 40 || !names.every((part) => name.test(part)))
    //     return new Response("Not found", { status: 404 })
    //
    //   const cache = edgeCache()
    //   const key = new Request(`${url.origin}/stylesheet/${file}`)
    //   const hit = cache && (await cache.match(key).catch(() => undefined))
    //   if (hit) return hit
    //
    //   // From the assets binding: a fetch of the site's own URL would not come back to this Worker.
    //   const binding = assets()
    //   const parts = await Promise.all(
    //     names.map(async (part) => {
    //       const request = new Request(`${url.origin}/_build/assets/${part}.css`)
    //       const response = await (binding ? binding.fetch(request) : fetch(request))
    //       return response.ok ? response.text() : undefined
    //     }),
    //   )
    //   if (parts.some((part) => part === undefined)) return new Response("Not found", { status: 404 })
    //   const response = new Response(parts.join("\n"), {
    //     headers: {
    //       "Content-Type": "text/css
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A page's stylesheets as one file, as pages linked them before they linked the shell's and their
// group's stylesheets (script/stylesheet-groups.ts): /stylesheet/<name>~<name>….css joins
// /_build/assets/<name>.css in the order given. Kept for one deploy, for pages still open from
// before it (script/retain-assets.ts keeps their files). The names carry content hashes, so the
// result never changes and is cached for a year, by browsers and at the edge.
const name = /^[\w-]+$/

 charset=utf-8",
      "Cache-Control": "public, max-age=31536000, immutable",
    },
  })
  if (cache) await cache.put(key, response.clone()).catch(() => {})
  return response
}"#;
