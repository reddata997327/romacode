//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/event.ts`.
//!
// Original imports:
//   import { Event } from "@romacode/schema/event"
//   import { Effect, Stream } from "effect"
//   import { HttpServerResponse } from "effect/http"
//   import { HttpApiBuilder } from "effect/http-api"
//   import { Api } from "../api"
//   import { EventFeed } from "../event-feed"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const EVENT_GROUP_TAG: &str = "server.event";

/// Identifier of an event record (`Event.ID.create()`).
pub type EventID = String;

/// A single bus event. `data` is an opaque pre-encoded payload; the schema
/// lives in the `schema` crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub id: EventID,
    pub type_: String,
    pub data: String,
}

impl Event {
    /// `Event.ID.create()`: time-ordered identifier. Without an external id
    /// crate a monotonic counter plus a stable prefix stands in.
    pub fn create() -> EventID {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        format!("evt_{:012}", COUNTER.fetch_add(1, Ordering::Relaxed))
    }
}

/// An SSE frame, i.e. what `EventFeed.frame` produces from an event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SseFrame {
    pub id: EventID,
    pub event: String,
    pub data: String,
}

impl SseFrame {
    /// Encode the frame using the `text/event-stream` wire format.
    pub fn encode(&self) -> String {
        format!("id: {}\nevent: {}\ndata: {}\n\n", self.id, self.event, self.data)
    }
}

/// The event subscription returned by `feed.subscribe(types)`.
#[derive(Debug, Clone)]
pub struct Subscription {
    pub id: String,
    /// The subscribed event types (empty = all types).
    pub types: Vec<String>,
    /// Snapshot of the events available right now; a live stream would push
    /// into this queue (the original wires an effect `Stream`).
    pub events: Vec<Event>,
}

/// `EventFeed.Service` stand-in.
#[derive(Debug, Clone, Default)]
pub struct EventFeedServiceStub;

impl EventFeedServiceStub {
    pub fn subscribe(&self, types: &[String]) -> Subscription {
        Subscription { id: format!("sub_{}", Event::create()), types: types.to_vec(), events: Vec::new() }
    }
}

/// The `server.event` handler group. The single raw operation
/// `event.subscribe` opens an SSE response that first emits a
/// `server.connected` frame and then the subscription events, merged with a
/// 15 second heartbeat (`: heartbeat\n\n`) that halts when the event stream
/// halts (`haltStrategy: "left"`).
#[derive(Debug, Clone, Default)]
pub struct EventHandler {
    pub feed: EventFeedServiceStub,
}

/// Response headers set on the stream response.
pub static EVENT_RESPONSE_HEADERS: &[(&str, &str)] = &[
    ("Cache-Control", "no-cache, no-transform"),
    ("X-Accel-Buffering", "no"),
    ("X-Content-Type-Options", "nosniff"),
];

pub const EVENT_CONTENT_TYPE: &str = "text/event-stream";
/// `Stream.tick("15 seconds")` interval.
pub const HEARTBEAT_INTERVAL_SECONDS: u64 = 15;
pub const HEARTBEAT_FRAME: &str = ": heartbeat\n\n";

/// Result of handling `event.subscribe`: the initial frame plus the queued
/// events, already text-encoded, ready for a plain iterator over the body.
#[derive(Debug, Clone)]
pub struct EventStreamResponse {
    pub content_type: &'static str,
    pub headers: Vec<(&'static str, &'static str)>,
    /// Iterating yields one chunk per frame or heartbeat tick.
    pub body: Vec<String>,
}

impl EventHandler {
    /// `handleRaw("event.subscribe", ...)`.
    pub fn event_subscribe(&self, types: &[String]) -> EventStreamResponse {
        let subscription = self.feed.subscribe(types);
        // Stream.make(EventFeed.frame({ ... "server.connected" })).pipe(Stream.concat(subscription.events))
        let mut body = Vec::new();
        body.push(
            SseFrame {
                id: Event::create(),
                event: "server.connected".to_string(),
                data: format!("{{\"stream\":\"{}\"}}", subscription.id),
            }
            .encode(),
        );
        for event in &subscription.events {
            body.push(
                SseFrame { id: event.id.clone(), event: event.type_.clone(), data: event.data.clone() }.encode(),
            );
        }
        // Heartbeat frames would interleave every 15s on a live stream.
        EventStreamResponse {
            content_type: EVENT_CONTENT_TYPE,
            headers: EVENT_RESPONSE_HEADERS.to_vec(),
            body,
        }
    }
}
