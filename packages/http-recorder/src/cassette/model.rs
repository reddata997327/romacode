//! Rust counterpart of the TypeScript module `romacode/packages/http-recorder/src/cassette/model.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import type { JsonValue } from "../api.js"
//   import { HttpInteractionSchema } from "../http/model.js"
//   import { WebSocketInteractionSchema } from "../websocket/model.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const CassetteMetadataSchema_SOURCE: &str = r#"Schema.Record(Schema.String, JsonValueSchema)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const InteractionSchema_SOURCE: &str = r#"Schema.Union([HttpInteractionSchema, WebSocketInteractionSchema]).pipe(
  Schema.toTaggedUnion("transport"),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Interaction = String /* Schema.Schema.Type<typeof InteractionSchema> */; // original: type Interaction = Schema.Schema.Type<typeof InteractionSchema>
pub const isHttpInteraction_SOURCE: &str = r#"InteractionSchema.guards.http"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const isWebSocketInteraction_SOURCE: &str = r#"InteractionSchema.guards.websocket"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const httpInteractions_SOURCE: &str = r#"(interactions: ReadonlyArray<Interaction>) => interactions.filter(isHttpInteraction)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const webSocketInteractions_SOURCE: &str = r#"(interactions: ReadonlyArray<Interaction>) =>
  interactions.filter(isWebSocketInteraction)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const CassetteSchema_SOURCE: &str = r#"Schema.Struct({
  version: Schema.Literal(1),
  metadata: Schema.optional(CassetteMetadataSchema),
  interactions: Schema.Array(InteractionSchema),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Cassette = String /* Schema.Schema.Type<typeof CassetteSchema> */; // original: type Cassette = Schema.Schema.Type<typeof CassetteSchema>
pub const decodeCassette_SOURCE: &str = r#"Schema.decodeUnknownSync(CassetteSchema)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const encodeCassette_SOURCE: &str = r#"Schema.encodeSync(CassetteSchema)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { CassetteMetadata, JsonValue } from "../api.js"

const JsonValueSchema = Schema.suspend(
  (): Schema.Codec<JsonValue> =>
    Schema.Union([
      Schema.Null,
      Schema.Boolean,
      Schema.Number,
      Schema.String,
      Schema.Array(JsonValueSchema),
      Schema.Record(Schema.String, JsonValueSchema),
    ]),
)"#;
