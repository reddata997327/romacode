//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/noindex.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { createMiddleware } from "@solidjs/start/middleware"
//   import { Resource } from "#resource"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns Record<string, string>).
pub fn stageHeaders(_stage: String /* "dev" | "production" */) {
    // return stage === "dev" ? { "X-Robots-Tag": "noindex, nofollow" } : {}
}
pub const noindexDev_SOURCE: &str = r#"(event, next) => {
  Object.entries(stageHeaders(Resource.App.stage)).forEach(([name, value]) => {
    event.res.headers.set(name, value)
    event.res.errHeaders.set(name, value)
  })
  return next()
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// dev.github.com/reddata997327/romacode runs every merge to dev, and search engines must never list it in place of
// github.com/reddata997327/romacode. Every response there asks them not to index it: the Worker's (pages, Markdown,
// redirects, errors) through this middleware, and the static assets the Worker never sees through
// the rule script/build.ts adds to dev's _headers. robots.txt keeps allowing the crawl, or crawlers
// would never see the header and dev pages already in an index would stay there.

type Middleware = ReturnType<typeof createMiddleware>[number]

/** The headers every response from a stage carries: none in production. */


// h3 adds the prepared headers to whatever a route returns, and the error headers to a status of 400 or more."#;
