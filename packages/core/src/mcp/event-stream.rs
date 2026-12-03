//! Rust counterpart of the TypeScript module `romacode/packages/core/src/mcp/event-stream.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schedule, Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const reopen_SOURCE: &str = r#"Schedule.min([Schedule.exponential("1 second"), Schedule.spaced("30 seconds")]).pipe(
  Schedule.jittered,
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default)]
pub struct EventStreamRejectedError {
}

impl EventStreamRejectedError {
}
#[derive(Debug, Clone, Default)]
pub struct EventStreamTerminatedError {
}

impl EventStreamTerminatedError {
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A dropped event stream or list-change listener reopens after a delay growing from a second to about 30 seconds,
// jittered so connections that broke together don't all reopen at the same moment.
/**
 * The server refused the subscription, as for an unknown event type, bad arguments or missing access.
 * Experimental: MCP Events is a beta extension; may change without compatibility guarantees.
 */
,
) {}

/**
 * The server ended the subscription, as when access was revoked or the event type was removed or changed.
 * Experimental: MCP Events is a beta extension; may change without compatibility guarantees.
 */
,
) {}"#;
