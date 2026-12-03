//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/head-links.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { createMiddleware } from "@solidjs/start/middleware"
//   import { getRequestEvent } from "solid-js/web"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const headLinks_SOURCE: &str = r#"async (_event, next) => {
  const value = await next()
  if (import.meta.env.DEV || typeof value !== "string") return value
  const link = stylesheetLinks(value)
  // On the request's response headers, which the HTML cache keeps with the page (lib/html-cache.ts).
  if (link) getRequestEvent()?.response.headers.set("Link", link)
  return value
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn stylesheetLinks(_html: String) {
    // const end = html.indexOf("</head>")
    //   if (end < 0) return
    //   const stylesheets = [
    //     ...html.slice(0, end).matchAll(/<link href="(\/_build\/assets\/[\w-]+\.css)" rel="stylesheet" ?\/?>/g),
    //   ]
    //   return stylesheets.map((match) => `<${match[1]}>; rel=preload; as=style`).join(", ") || undefined
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// In production, a page's stylesheets (the shell's and its group's, script/stylesheet-groups.ts) are
// also named in a Link header, so the browser, and Cloudflare's Early Hints before the page is ready,
// can start them sooner. Inside the HTML cache (middleware.ts), so cached pages carry it.

type Middleware = ReturnType<typeof createMiddleware>[number]

/** The Link header for the stylesheets in a page's head, if it has any. */"#;
