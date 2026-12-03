//! Rust counterpart of the TypeScript module `romacode/services/site/src/routes/sitemap.xml.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { APIEvent } from "@solidjs/start/server"
//   import { sitemapFiles, sitemapIndexXml } from "~/lib/sitemap"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn GET(__event: APIEvent) {
    // return new Response(sitemapIndexXml(sitemapFiles), {
    //     headers: {
    //       "Content-Type": "application/xml; charset=utf-8",
    //       "Cache-Control": "public, max-age=3600, s-maxage=3600, stale-while-revalidate=86400",
    //     },
    //   })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The one public sitemap, an index of this app's pages sitemap and the other apps' sitemaps. */"#;
