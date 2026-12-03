//! Rust counterpart of the TypeScript module `romacode/packages/server/src/request-site.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect } from "effect"
//   import { HttpMiddleware, HttpServerRequest, HttpServerResponse } from "effect/http"
//   import { type CorsOptions, isAllowedRequestOrigin } from "./cors"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn rejected(_request: String /* HttpServerRequest.HttpServerRequest */, _options: CorsOptions) {
    // const site = request.headers["sec-fetch-site"]
    //   if (site !== "cross-site" && site !== "same-site") return false
    //   const pathname = new URL(request.url, "http://localhost").pathname
    //   if (pathname !== "/api" && !pathname.startsWith("/api/")) return false
    //   if (ARTIFACT_VIEW.test(pathname)) return false
    //   if (request.headers["sec-fetch-mode"] === "navigate") return true
    //   const origin = request.headers.origin
    //   return origin !== undefined && !isAllowedRequestOrigin(origin, request.headers.host, options)
}
pub const middleware_SOURCE: &str = r#"(options?: CorsOptions) =>
  HttpMiddleware.make((app) =>
    Effect.gen(function* () {
      const request = yield* HttpServerRequest.HttpServerRequest
      if (!rejected(request, options)) return yield* app
      return HttpServerResponse.jsonUnsafe(
        { _tag: "ForbiddenError", message: "Cross-site requests to the API are not allowed" },
        { status: 403 },
      )
    }),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Artifact pages render in sandboxed frames, so their own requests come from an opaque origin.
const ARTIFACT_VIEW = /^\/api\/experimental\/artifacts\/[^/]+\/view(\/|$)/

/**
 * API routes are called by scripts and native clients, not opened as pages from other sites. Browsers label requests
 * with Sec-Fetch-Site and Sec-Fetch-Mode; another site may navigate to the API or call it only from an allowed CORS
 * origin. Clients that send no Sec-Fetch headers (CLI, TUI, SDK, mobile) and same-origin or typed-in requests pass.
 */"#;
