//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/groups/message.rs`.
//!
//! Original imports:
//!   import { Session } from "@romacode/schema/session"
//!   import { SessionMessage } from "@romacode/schema/session-message"
//!   import { Location } from "@romacode/schema/location"
//!   import { Schema, Struct } from "effect"
//!   import { HttpApiEndpoint, HttpApiGroup, OpenApi } from "effect/http-api"
//!   import { InvalidCursorError, SessionNotFoundError, UnknownError } from "../errors.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// ---------------------------------------------------------------------------
// Message types
// ---------------------------------------------------------------------------

/// Keyed by message type so a new message type cannot be left out of the
/// filter (`MessageTypes`).
pub const MESSAGE_TYPES: &[&str] = &[
    "agent-switched",
    "model-switched",
    "location-switched",
    "user",
    "synthetic",
    "system",
    "skill",
    "shell",
    "assistant",
    "compaction",
    "idle",
];

/// `SessionMessage.Type` validation: every wire type must be in the table.
pub fn is_message_type(value: &str) -> bool {
    MESSAGE_TYPES.contains(&value)
}

/// Message order for the first page.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MessageOrder {
    #[default]
    Asc,
    Desc,
}

impl MessageOrder {
    pub fn as_str(&self) -> &'static str {
        match self {
            MessageOrder::Asc => "asc",
            MessageOrder::Desc => "desc",
        }
    }
}

/// `SessionMessagesQuery`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionMessagesQuery {
    /// Maximum number of messages to return (1..=200). When omitted, the
    /// endpoint returns its default page size.
    pub limit: Option<u32>,
    /// Message order for the first page. Use desc for newest first or asc
    /// for oldest first.
    pub order: Option<MessageOrder>,
    /// Opaque pagination cursor returned as cursor.previous or cursor.next
    /// in the previous response. Do not combine with order.
    pub cursor: Option<String>,
    /// Filter by message type before pagination. When omitted, all message
    /// types are returned. Pass the same type when following cursors.
    pub r#type: Option<String>,
}

impl SessionMessagesQuery {
    /// Validation sketch for the query schema.
    pub fn validate(&self) -> Result<(), String> {
        if let Some(limit) = self.limit {
            if limit < 1 || limit > 200 {
                return Err(format!("limit must be between 1 and 200, got {limit}"));
            }
        }
        if let Some(t) = &self.r#type {
            if !is_message_type(t) {
                return Err(format!("unknown message type: {t}"));
            }
        }
        if self.cursor.is_some() && self.order.is_some() {
            return Err("cursor must not be combined with order".to_string());
        }
        Ok(())
    }
}

/// `Location.PublicRef` stand-in.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicLocationRef {
    pub directory: String,
}

/// `PublicLocationSwitched` - the location-switched variant with a public ref.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicLocationSwitched {
    pub base_id: String,
    pub time_created: f64,
    pub location: PublicLocationRef,
    pub projectID: Option<String>,
    pub subpath: Option<String>,
    pub previous: Option<PublicPreviousLocation>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicPreviousLocation {
    pub location: PublicLocationRef,
    pub projectID: Option<String>,
    pub subpath: Option<String>,
}

/// `PublicSessionMessage` - the client-facing message union. All variants
/// beyond the location switch are the schema shapes; this mirror keeps a
/// generic typed variant for them (see the session-message schema mirror).
#[derive(Debug, Clone, PartialEq)]
pub enum PublicSessionMessage {
    LocationSwitched(PublicLocationSwitched),
    /// Any other message shape, keyed by its `type` tag.
    Typed { r#type: String, data: JsonValue },
}

impl Default for PublicSessionMessage {
    fn default() -> Self {
        PublicSessionMessage::Typed {
            r#type: "synthetic".to_string(),
            data: JsonValue::default(),
        }
    }
}

impl PublicSessionMessage {
    pub fn kind(&self) -> &str {
        match self {
            PublicSessionMessage::LocationSwitched(_) => "location-switched",
            PublicSessionMessage::Typed { r#type, .. } => r#type,
        }
    }
}

/// `MessagesCursor`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MessagesCursor {
    pub previous: Option<String>,
    pub next: Option<String>,
}

/// `SessionMessagesResponse`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionMessagesResponse {
    pub data: Vec<PublicSessionMessage>,
    pub cursor: MessagesCursor,
}

/// Experimental: the `session.messages` response for clients that opt into
/// `experimental-media-uri`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionMediaMessagesResponse {
    pub data: Vec<PublicSessionMessage>,
    pub cursor: MessagesCursor,
}

/// Experimental: the `session.message` response for clients that opt into
/// `experimental-media-uri`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionMediaMessageResponse {
    pub data: PublicSessionMessage,
}

// ---------------------------------------------------------------------------
// Group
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

/// `MessageGroup` - `server.message`: experimental message routes.
///
/// Endpoints:
/// - `session.messages` - `GET /api/session/:sessionID/message`: list a
///   session's messages, optionally filtered by type. Follow cursor.next or
///   cursor.previous with the same type filter. Items still in the inbox
///   aren't included.
pub fn MessageGroup() -> ApiGroup {
    ApiGroup {
        id: "server.message".to_string(),
        title: "session".to_string(),
        description: "Experimental message routes.".to_string(),
        endpoints: vec![Endpoint {
            id: "session.message.list".to_string(),
            method: "GET".to_string(),
            path: "/api/session/:sessionID/message".to_string(),
            summary: "Get session messages".to_string(),
            description: "List a session's messages, optionally filtered by type. Follow cursor.next or cursor.previous with the same type filter. Items still in the inbox aren't included.".to_string(),
        }],
    }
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
