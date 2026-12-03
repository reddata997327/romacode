//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/groups/blob.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { BlobStore } from "@romacode/schema/blob-store"
//   import { Session } from "@romacode/schema/session"
//   import { Schema } from "effect"
//   import { HttpApiEndpoint, HttpApiSchema, OpenApi } from "effect/http-api"
//   import { PositiveInt } from "@romacode/schema/schema"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ListQuery_SOURCE: &str = r#"Schema.Struct({
  sessionID: Schema.optional(Session.ID).annotate({ description: "Only blobs made in this session." }),
  limit: Schema.NumberFromString.pipe(Schema.decodeTo(PositiveInt), Schema.optional).annotate({
    description: "Maximum number of blobs to return. Defaults to 50.",
  }),
  cursor: BlobStore.ListCursor.pipe(Schema.optional).annotate({
    description:
      "Opaque cursor from a previous page's cursor.next or cursor.previous. It carries that page's filter, so sessionID is ignored.",
  }),
}).annotate({ identifier: "Blob.ListQuery" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ListQuery = String /* typeof ListQuery.Type */; // original: type ListQuery = typeof ListQuery.Type
pub const CreateQuery_SOURCE: &str = r#"Schema.Struct({
  name: Schema.optional(Schema.String).annotate({ description: "A display name, such as the file name." }),
  sessionID: Schema.optional(Session.ID).annotate({
    description: "The session the blob belongs with. A label only: deleting the session keeps the blob.",
  }),
}).annotate({ identifier: "Blob.CreateQuery" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CreateQuery = String /* typeof CreateQuery.Type */; // original: type CreateQuery = typeof CreateQuery.Type
pub const UpdatePayload_SOURCE: &str = r#"Schema.Struct({
  name: Schema.optional(Schema.String),
  metadata: Schema.optional(BlobStore.Metadata).annotate({
    description: "Replaces the blob's metadata. At most 100 KB as JSON.",
  }),
}).annotate({ identifier: "Blob.UpdatePayload" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type UpdatePayload = String /* typeof UpdatePayload.Type */; // original: type UpdatePayload = typeof UpdatePayload.Type
pub const BlobEndpoints_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const EXPERIMENTAL = "Experimental: may change without compatibility guarantees."

const params = { blobID: BlobStore.ID }

const annotations = (identifier: string, summary: string, description: string) =>
  OpenApi.annotations({
    identifier: `experimental.blob.${identifier}`,
    summary,
    description: `${description} ${EXPERIMENTAL}`,
    // The routes share the `server.experimental` group with the persistent PTY prototype; tag them on their own.
    transform: (operation) => ({ ...operation, tags: ["experimental"] }),
  })

/** Lives in the `server.experimental` group (see `groups/experimental.ts`). */
 an image's or video's size and a video's length are read from its headers.`,
    ),
  ),
  HttpApiEndpoint.get("blob.get", "/api/experimental/blob/:blobID", {
    params,
    success: Schema.Struct({ data: BlobStore.Info }),
    error: [BlobNotFoundError],
  }).annotateMerge(annotations("get", "Get blob", "Read a stored blob's info. Its bytes are at /content.")),
  // Raw, so it can stream the bytes and answer Range and 304 itself.
  HttpApiEndpoint.get("blob.content", "/api/experimental/blob/:blobID/content", {
    params,
    success: Schema.Uint8Array.pipe(HttpApiSchema.asUint8Array()),
    error: [BlobNotFoundError],
  }).annotateMerge(
    annotations(
      "content",
      "Read blob content",
      "Stream a stored blob's bytes, such as a generated video, with single byte Range, ETag and 304 Not Modified support.",
    ),
  ),
  HttpApiEndpoint.patch("blob.update", "/api/experimental/blob/:blobID", {
    params,
    payload: UpdatePayload,
    success: Schema.Struct({ data: BlobStore.Info }),
    error: [BlobNotFoundError, InvalidRequestError],
  }).annotateMerge(
    annotations(
      "update",
      "Update blob",
      `Change a blob's name or metadata. Its bytes, and what was read from them, never change.`,
    ),
  ),
  HttpApiEndpoint.delete("blob.remove", "/api/experimental/blob/:blobID", {
    params,
    success: HttpApiSchema.NoContent,
    error: [BlobNotFoundError],
  }).annotateMerge(annotations("remove", "Delete blob", `Delete a blob and its bytes.`)),
] as const"#;
