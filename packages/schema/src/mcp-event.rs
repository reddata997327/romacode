//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/mcp-event.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { Event } from "./event.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ToolsChanged_SOURCE: &str = r#"Event.ephemeral({
  type: "mcp.tools.changed",
  schema: {
    server: Schema.String,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ResourcesChanged_SOURCE: &str = r#"Event.ephemeral({
  type: "mcp.resources.changed",
  schema: {
    server: Schema.String,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const StatusChanged_SOURCE: &str = r#"Event.ephemeral({
  type: "mcp.status.changed",
  schema: {
    server: Schema.String,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ExperimentalEvent_SOURCE: &str = r#"Event.ephemeral({
  type: "experimental.mcp.event",
  schema: {
    /** The subscription that received it. */
    id: Schema.String,
    server: Schema.String,
    name: Schema.String,
    eventId: Schema.String,
    timestamp: Schema.String,
    data: Schema.Json,
    /** Where the subscription resumes from after this event"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ExperimentalSubscriptionChanged_SOURCE: &str = r#"Event.ephemeral({
  type: "experimental.mcp.subscription.changed",
  schema: {
    id: Schema.String,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Definitions_SOURCE: &str = r#"Event.inventory(
  ToolsChanged,
  ResourcesChanged,
  StatusChanged,
  ExperimentalEvent,
  ExperimentalSubscriptionChanged,
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Emitted whenever a server's connection status settles (connected, failed, needs_auth, closed) so
// observers can refresh status without polling.
// Experimental: MCP Events is a draft extension; may change without compatibility guarantees.

/** One event from an MCP Events subscription. Delivery is at least once: dedupe on `id` and `eventId`. */
 null when the event type has no replay. */
    cursor: Schema.NullOr(Schema.String),
    /** The server skipped events before this one, which it could not replay. */
    truncated: Schema.optional(Schema.Boolean),
  },
})

/** A subscription's status changed; read it with the MCP service's `subscriptions`. */"#;
