//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/groups/event.ts`.
//!
//! Original imports:
//!   import { Space } from "@romacode/schema/space"
//!   import { Event } from "@romacode/schema/event"
//!   import { EventManifest } from "@romacode/schema/event-manifest"
//!   import { Location } from "@romacode/schema/location"
//!   import type { Definition } from "@romacode/schema/event"
//!   import { Schema } from "effect"
//!   import { HttpApiEndpoint, HttpApiGroup, HttpApiSchema, OpenApi } from "effect/http-api"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// ---------------------------------------------------------------------------
// Event payload shape (V2Event)
// ---------------------------------------------------------------------------

/// `Location.PublicRef` stand-in.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicLocationRef {
    pub directory: String,
}

/// `V2Event.rpc` - plugin RPC event, type matching `rpc.` + any suffix.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RpcEvent {
    /// `Event.ID`, starts with `evt_`.
    pub id: String,
    /// Milliseconds since the Unix epoch.
    pub created: f64,
    pub metadata: Option<Vec<(String, JsonValue)>>,
    /// Always starts with `"rpc."`.
    pub r#type: String,
    pub location: PublicLocationRef,
    pub data: Vec<(String, JsonValue)>,
}

/// The injected `server.connected` event, sent once at the head of a stream.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ServerConnectedEvent {
    pub id: String,
    pub created: f64,
    pub metadata: Option<Vec<(String, JsonValue)>>,
    pub location: Option<PublicLocationRef>,
    /// This stream's random ID, which addresses it, e.g. in
    /// experimental.space.subscribe. Optional for clients and fixtures that
    /// predate it; the server always sends it.
    pub stream: Option<String>,
}

/// `V2Event` - the union of caller definitions, space events, the rpc event,
/// and `server.connected`.
#[derive(Debug, Clone, PartialEq)]
pub enum RomacodeEvent {
    Rpc(RpcEvent),
    ServerConnected(ServerConnectedEvent),
    /// Any other definition from the manifest or space inventory, kept
    /// generic (type + data).
    Typed { r#type: String, data: JsonValue },
}

impl Default for RomacodeEvent {
    fn default() -> Self {
        RomacodeEvent::ServerConnected(ServerConnectedEvent::default())
    }
}

/// `isRomacodeEvent(event)` - accepted feed payloads: `server.connected`,
/// manifest/server events, or `rpc.`-prefixed plugin events.
pub fn isRomacodeEvent(event_type: &str) -> bool {
    event_type == "server.connected" || event_type.starts_with("rpc.") || is_server_event(event_type)
}

/// `EventManifest.isServer(event)` stand-in: server-owned event types.
fn is_server_event(event_type: &str) -> bool {
    matches!(event_type, "server.connected" | "server.error" | "server.heartbeat")
}

// ---------------------------------------------------------------------------
// Subscribe query
// ---------------------------------------------------------------------------

/// `EventSubscribeQuery`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EventSubscribeQuery {
    /// Only send events of these types, plus the initial server.connected
    /// event. When omitted, all events are sent. Values are definition types
    /// or `rpc.`-prefixed plugin event types.
    pub types: Option<Vec<String>>,
}

impl EventSubscribeQuery {
    /// Validation sketch: an `rpc.` filter must carry a suffix.
    pub fn validate(&self) -> Result<(), String> {
        if let Some(types) = &self.types {
            for t in types {
                if t == "rpc." || (t.starts_with("rpc.") && t.len() == 4) {
                    return Err(format!("invalid event type filter: {t}"));
                }
            }
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Group construction
// ---------------------------------------------------------------------------

/// One HTTP endpoint inside a group (shared shape with the api.rs mirror).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Endpoint {
    pub id: String,
    pub method: String,
    pub path: String,
    pub summary: String,
    pub description: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ApiGroup {
    pub id: String,
    pub title: String,
    pub description: String,
    pub endpoints: Vec<Endpoint>,
}

/// `makeEventGroup(definitions)` - the `server.event` group exposing
/// `GET /api/event` as a Server-Sent-Events stream. Volatile by contract: a
/// slow consumer overflows and fails the stream, and events during
/// disconnection are missed.
pub fn makeEventGroup(definitions: &[String]) -> ApiGroup {
    let mut endpoints = Vec::new();
    endpoints.push(Endpoint {
        id: "event.subscribe".to_string(),
        method: "GET".to_string(),
        path: "/api/event".to_string(),
        summary: "Subscribe to events".to_string(),
        description:
            "Subscribe to native events and plugin RPC events across all server locations. Volatile by contract: a slow consumer overflows and fails the stream, and events during disconnection are missed."
                .to_string(),
    });
    let _ = definitions;
    ApiGroup {
        id: "server.event".to_string(),
        title: "event".to_string(),
        description: "Experimental event stream routes.".to_string(),
        endpoints,
    }
}

/// `EventGroup` - the default group built from `EventManifest.ServerDefinitions`.
pub fn EventGroup() -> ApiGroup {
    makeEventGroup(&manifest_server_definitions())
}

/// `EventManifest.ServerDefinitions` stand-in.
pub fn manifest_server_definitions() -> Vec<String> {
    vec![
        "server.connected".to_string(),
        "server.error".to_string(),
        "server.heartbeat".to_string(),
    ]
}

/// Opaque JSON value.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum JsonValue {
    #[default]
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}
