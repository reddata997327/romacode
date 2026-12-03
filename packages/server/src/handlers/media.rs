//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/media.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Database } from "@romacode/core/database/database"
//   import { SessionBlob } from "@romacode/core/session/blob"
//   import { FileNotFoundError } from "@romacode/protocol/errors"
//   import { Effect } from "effect"
//   import { type HttpServerRequest, HttpServerResponse } from "effect/http"
//   import { ContentHeaders } from "../content-headers"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const makeMediaGet_SOURCE: &str = r#"Effect.gen(function* () {
  const { db } = yield* Database.Service
  return (hash: string, request: HttpServerRequest.HttpServerRequest) =>
    Effect.gen(function* () {
      const path = `/api/experimental/media/${hash}`
      const blob = yield* SessionBlob.read(db, hash)
      if (!blob) return yield* new FileNotFoundError({ path, message: `Media blob not found: ${hash}` })
      const etag = `"${hash}"`
      const inline = INLINE_IMAGE_MIMES.has(blob.mime)
      const headers = {
        "cache-control": CACHE_CONTROL,
        etag,
        "content-disposition": ContentHeaders.disposition(""),
        "content-security-policy": ContentHeaders.CONTENT_SECURITY_POLICY,
        "x-content-type-options": "nosniff",
      }
      if (matchesIfNoneMatch(request.headers["if-none-match"], etag))
        return HttpServerResponse.empty({ status: 304, headers })
      return HttpServerResponse.uint8Array(blob.data, {
        status: 200,
        contentType: inline ? blob.mime : "application/octet-stream",
        headers,
      })
    })
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const INLINE_IMAGE_MIMES = new Set(["image/png", "image/jpeg", "image/gif", "image/webp"])
const CACHE_CONTROL = "private, max-age=31536000, immutable"

/** `media.get` in the `server.experimental` group; serves only blobs a message or inbox item still references. */
function matchesIfNoneMatch(ifNoneMatch: string | undefined, etag: string) {
  if (ifNoneMatch === undefined) return false
  return ifNoneMatch.split(",").some((tag) => {
    const trimmed = tag.trim()
    return trimmed === "*" || trimmed.replace(/^w\//i, "") === etag
  })
}"#;
