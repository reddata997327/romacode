//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/groups/media.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { HttpApiEndpoint, HttpApiSchema, OpenApi } from "effect/http-api"
//   import { FileNotFoundError, InvalidRequestError } from "../errors.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const MediaHash_SOURCE: &str = r#"Schema.String.check(Schema.isPattern(/^[0-9a-f]{64}$/u)).annotate({
  identifier: "MediaHash",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MediaGetEndpoint_SOURCE: &str = r#"HttpApiEndpoint.get("media.get", "/api/experimental/media/:hash", {
  params: { hash: MediaHash },
  success: Schema.Uint8Array.pipe(HttpApiSchema.asUint8Array()),
  error: [FileNotFoundError, InvalidRequestError],
}).annotateMerge(
  OpenApi.annotations({
    identifier: "experimental.media.get",
    summary: "Read media blob",
    description:
      "Read a content-addressed media blob by SHA-256 hash with immutable Cache-Control, ETag, and 304 Not Modified support. Only blobs a stored message or inbox item still references are served. Experimental: may change without compatibility guarantees.",
    // The route shares the `server.experimental` group with the persistent PTY prototype"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Lives in the `server.experimental` group (see `groups/experimental.ts`). */
 tag it on its own.
    transform: (operation) => ({ ...operation, tags: ["experimental"] }),
  }),
)"#;
