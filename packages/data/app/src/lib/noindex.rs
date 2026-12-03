//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/lib/noindex.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { createMiddleware } from "@solidjs/start/middleware"
//   import { Resource } from "@romacode/data-core/resource"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns Record<string, string>).
pub fn stageHeaders() {
    // if (!process.env.STAGE) return {}
    //   return Resource.App.stage === "production" ? {} : { "X-Robots-Tag": "noindex, nofollow" }
}
pub const noindexOutsideProduction_SOURCE: &str = r#"(event, next) => {
  Object.entries(stageHeaders()).forEach(([name, value]) => {
    event.res.headers.set(name, value)
    event.res.errHeaders.set(name, value)
  })
  return next()
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Only production may be indexed: dev.github.com/reddata997327/romacode and the personal stages run unreleased builds, and
// search engines must never list them in place of github.com/reddata997327/romacode. Every response there asks them not
// to index it: the Worker's through this middleware, and the static assets the Worker never sees
// through the rule vite.config.ts adds to those stages' _headers.

type Middleware = ReturnType<typeof createMiddleware>[number]

/**
 * The headers every response from this stage carries: none in production, or when STAGE is unset (`vite dev` on its
 * own). services/data sets STAGE for the build as well as on the Worker.
 */


// h3 adds the prepared headers to whatever a route returns, and the error headers to a status of 400 or more."#;
