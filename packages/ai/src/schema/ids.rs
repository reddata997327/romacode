//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/schema/ids.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ProtocolID_SOURCE: &str = r#"Schema.String"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ProtocolID = String /* Schema.Schema.Type<typeof ProtocolID> */; // original: type ProtocolID = Schema.Schema.Type<typeof ProtocolID>
pub const RouteID_SOURCE: &str = r#"Schema.String"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type RouteID = String /* Schema.Schema.Type<typeof RouteID> */; // original: type RouteID = Schema.Schema.Type<typeof RouteID>
pub const ModelID_SOURCE: &str = r#"Schema.String.pipe(Schema.brand("AI.ModelID"))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ModelID = String /* typeof ModelID.Type */; // original: type ModelID = typeof ModelID.Type
pub const ProviderID_SOURCE: &str = r#"Schema.String.pipe(Schema.brand("AI.ProviderID"))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ProviderID = String /* typeof ProviderID.Type */; // original: type ProviderID = typeof ProviderID.Type
pub const ResponseID_SOURCE: &str = r#"Schema.String"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ResponseID = String /* Schema.Schema.Type<typeof ResponseID> */; // original: type ResponseID = Schema.Schema.Type<typeof ResponseID>
pub const ContentBlockID_SOURCE: &str = r#"Schema.String"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ContentBlockID = String /* Schema.Schema.Type<typeof ContentBlockID> */; // original: type ContentBlockID = Schema.Schema.Type<typeof ContentBlockID>
pub const ToolCallID_SOURCE: &str = r#"Schema.String"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ToolCallID = String /* Schema.Schema.Type<typeof ToolCallID> */; // original: type ToolCallID = Schema.Schema.Type<typeof ToolCallID>

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Stable string identifier for a protocol implementation. */
/** Stable string identifier for the runnable route. */"#;
