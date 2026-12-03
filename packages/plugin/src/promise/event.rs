//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/promise/event.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { RomacodeEvent } from "@romacode/client"
//   import type { SelectedEvent, SubscribeOptions } from "@romacode/client/promise/api"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct EventDomain {
    pub subscribe: String /* <Type extends EventType = EventType>( */,
    pub options: Option<String /* SubscribeOptions<Type>, */>,
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Space events go only to event stream subscribers of their space, never to plugins.
type EventType = Exclude<RomacodeEvent["type"], "server.connected" | `experimental.space.${string}`>"#;
