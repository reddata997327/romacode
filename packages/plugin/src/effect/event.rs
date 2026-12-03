//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/effect/event.ts`.
//!
// Original imports:
//   import type { EventSubscribeInput, EventSubscribeOutput, SelectedEvent } from "@romacode/client/effect/api"
//   import type { Stream } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// `type EventType = NonNullable<EventSubscribeInput["types"]>[number]`
pub type EventType = String;

/// One delivered event from the server bus: `type` selects the payload shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectedEvent {
    pub event_type: EventType,
    /// Serialized properties of the typed payload.
    pub properties: Vec<(String, String)>,
}

/// Subscription input: `types` filters the bus; empty/None subscribes to all.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EventSubscribeInput {
    pub types: Option<Vec<EventType>>,
}

/// Subscription output: an unbounded queue of selected events. The original
/// models it as an effect `Stream`; the port exposes a plain iterator-friendly
/// Vec plus a `next` handle comment.
#[derive(Debug, Clone, Default)]
pub struct EventSubscribeOutput {
    /// Snapshot of events already available; a live stream would block on
    /// `recv()` per element.
    pub buffered: Vec<SelectedEvent>,
}

/// `EventDomain.subscribe({ types? }): Stream<SelectedEvent>`
///
/// The domain interface. In the original it is a service capability backed by
/// the client's effect API; here it is a trait returning an iterator.
pub trait EventDomain {
    fn subscribe(&self, input: Option<EventSubscribeInput>) -> Box<dyn Iterator<Item = SelectedEvent>>;
}

/// Convenience: collect the whole snapshot for tests and tools.
pub fn subscribe_all(domain: &dyn EventDomain, input: Option<EventSubscribeInput>) -> Vec<SelectedEvent> {
    domain.subscribe(input).collect()
}
