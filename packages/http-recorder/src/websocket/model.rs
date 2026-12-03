//! Rust counterpart of the TypeScript module `romacode/packages/http-recorder/src/websocket/model.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const WebSocketEventSchema_SOURCE: &str = r#"Schema.Union([
  Schema.Struct({
    direction: Schema.Literals(["client", "server"]),
    kind: Schema.tag("text"),
    body: Schema.String,
  }),
  Schema.Struct({
    direction: Schema.Literals(["client", "server"]),
    kind: Schema.tag("binary"),
    body: Schema.String,
    bodyEncoding: Schema.Literal("base64"),
  }),
])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type WebSocketEvent = String /* Schema.Schema.Type<typeof WebSocketEventSchema> */; // original: type WebSocketEvent = Schema.Schema.Type<typeof WebSocketEventSchema>
pub const WebSocketInteractionSchema_SOURCE: &str = r#"Schema.Struct({
  transport: Schema.tag("websocket"),
  connection: Schema.optional(
    Schema.Struct({
      sequence: Schema.Number,
      url: Schema.String,
      protocols: Schema.Array(Schema.String),
      close: Schema.Struct({
        code: Schema.Number,
        reason: Schema.String,
      }),
    }),
  ),
  events: Schema.Array(WebSocketEventSchema),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type WebSocketInteraction = String; // original interface had only unsupported members
