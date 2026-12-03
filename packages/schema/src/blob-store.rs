//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/blob-store.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Result, Schema, SchemaParser } from "effect"
//   import { Base64Url } from "effect/encoding"
//   import { descending } from "./identifier.js"
//   import { statics } from "./schema.js"
//   import { SessionID } from "./session-id.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ID_SOURCE: &str = r#"Schema.String.check(Schema.isPattern(/^blob_[0-9a-f]{12}[0-9A-Za-z]{14}$/u)).pipe(
  Schema.brand("Blob.ID"),
  Schema.annotate({
    identifier: "Blob.ID",
    description: "A stored blob, such as a generated video or an uploaded image",
  }),
  statics((schema) => ({
    create: () => schema.make("blob_" + descending()),
  })),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ID = String /* typeof ID.Type */; // original: type ID = typeof ID.Type
pub const Metadata_SOURCE: &str = r#"Schema.Record(Schema.String, Schema.Json).annotate({ identifier: "Blob.Metadata" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Metadata = String /* typeof Metadata.Type */; // original: type Metadata = typeof Metadata.Type
pub const METADATA_LIMIT_SOURCE: &str = r#"100 * 1024"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Size_SOURCE: &str = r#"Schema.Struct({ width: Schema.Finite, height: Schema.Finite }).annotate({
  identifier: "Blob.Size",
  description: "Display size in pixels, rotation applied, read from the bytes when stored",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Size = String /* typeof Size.Type */; // original: type Size = typeof Size.Type
pub const Info_SOURCE: &str = r#"Schema.Union([
  Schema.Struct({ type: Schema.Literal("image"), ...base, size }).annotate({ identifier: "Blob.Image" }),
  Schema.Struct({ type: Schema.Literal("video"), ...base, size, durationMs: duration }).annotate({
    identifier: "Blob.Video",
  }),
  Schema.Struct({ type: Schema.Literal("audio"), ...base, durationMs: duration }).annotate({
    identifier: "Blob.Audio",
  }),
  Schema.Struct({ type: Schema.Literal("file"), ...base }).annotate({ identifier: "Blob.File" }),
])
  .pipe(Schema.toTaggedUnion("type"))
  .annotate({ identifier: "Blob.Info" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Info = String /* typeof Info.Type */; // original: type Info = typeof Info.Type
pub const ListCursor_SOURCE: &str = r#"Schema.String.pipe(
  Schema.brand("Blob.ListCursor"),
  Schema.annotate({
    identifier: "Blob.ListCursor",
    description: "Opaque pagination cursor returned as cursor.previous or cursor.next in the previous response.",
  }),
  statics((schema) => {
    const make = SchemaParser.make(schema)
    return {
      make: (input: typeof ListAnchor.Type) => make(Base64Url.encode(encodeListAnchor(input))),
      parse: (input: string) =>
        Effect.suspend(() => {
          const result = Base64Url.decodeString(input)
          return Result.isFailure(result)
            ? Effect.fail("Invalid cursor" as const)
            : decodeListAnchor(result.success).pipe(Effect.mapError(() => "Invalid cursor" as const))
        }),
    }
  }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ListCursor = String /* typeof ListCursor.Type */; // original: type ListCursor = typeof ListCursor.Type

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Strict, because the server names files after it.
/** Client-owned annotations, opaque to the server. The server takes at most {@link METADATA_LIMIT} bytes of it as JSON. */
const base = {
  id: ID,
  sessionID: Schema.optional(SessionID).annotate({
    description: "The session the blob was made in. A label only: deleting the session keeps the blob.",
  }),
  mime: Schema.String,
  bytes: Schema.Finite,
  name: Schema.optional(Schema.String),
  metadata: Schema.optional(Metadata),
  time: Schema.Struct({ created: Schema.Finite, updated: Schema.Finite }),
}
const duration = Schema.optional(Schema.Finite).annotate({
  description: "Length in milliseconds, read from the bytes when stored. Missing when the headers don't say.",
})
const size = Schema.optional(Size).annotate({ description: "Missing when the headers don't say." })

/** What the blob is, from its type: the facts read from its bytes depend on it. */
const ListAnchor = Schema.Struct({
  sessionID: Schema.optional(SessionID),
  time: Schema.Finite,
  id: ID,
  direction: Schema.Literals(["previous", "next"]),
})
const ListAnchorJson = Schema.fromJsonString(ListAnchor)
const encodeListAnchor = Schema.encodeSync(ListAnchorJson)
const decodeListAnchor = Schema.decodeUnknownEffect(ListAnchorJson)

/** Carries the filter of the request that produced it and the blob the next page starts after. */"#;
