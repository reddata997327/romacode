//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/groups/session.ts`.
//!
//! Original imports:
//!   import { SessionMessage } from "@romacode/schema/session-message"
//!   import { SessionInbox } from "@romacode/schema/session-inbox"
//!   import { PromptInput } from "@romacode/schema/prompt-input"
//!   import { Session } from "@romacode/schema/session"
//!   import { SessionStats } from "@romacode/schema/session-stats"
//!   import { TokenUsage } from "@romacode/schema/token-usage"
//!   import { Money } from "@romacode/schema/money"
//!   import { InstructionEntry } from "@romacode/schema/instruction-entry"
//!   import { Project } from "@romacode/schema/project"
//!   import { DateTimeUtcFromMillis, NonNegativeInt, optional, PositiveInt } from "@romacode/schema/schema"
//!   import { Event } from "@romacode/schema/event"
//!   import { SessionLegacy } from "@romacode/schema/session-legacy"
//!   import { Context, Schema, SchemaGetter, Struct } from "effect"
//!   import { HttpApiEndpoint, HttpApiGroup, HttpApiMiddleware, HttpApiSchema, OpenApi } from "effect/http-api"
//!   import { ConflictError, LocationNotFoundError, CommandExecutionError, CommandNotFoundError,
//!            FormAlreadySettledError, FormInvalidAnswerError, FormNotFoundError, InvalidCursorError,
//!            InvalidRequestError, MessageNotFoundError, ServiceUnavailableError, SessionBusyError,
//!            SessionNotFoundError, SkillLoadError, SkillNotFoundError, UnknownError } from "../errors.js"
//!   import { Agent } from "@romacode/schema/agent"
//!   import { Skill } from "@romacode/schema/skill"
//!   import { Model } from "@romacode/schema/model"
//!   import { Location } from "@romacode/schema/location"
//!   import { SessionEvent } from "@romacode/schema/session-event"
//!   import { EventLog } from "@romacode/schema/event-log"
//!   import { FileDiff } from "@romacode/schema/file-diff"
//!   import { Form } from "@romacode/schema/form"
//!   import { PublicSessionMessage } from "./message.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// ---------------------------------------------------------------------------
// Query / payload shapes
// ---------------------------------------------------------------------------

/// Session order for the first page: "asc" | "desc".
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SessionOrder {
    #[default]
    Asc,
    Desc,
}

impl SessionOrder {
    pub fn as_str(&self) -> &'static str {
        match self {
            SessionOrder::Asc => "asc",
            SessionOrder::Desc => "desc",
        }
    }
}

/// Archive-state query filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchivedFilter {
    True,
    False,
}

/// `SessionsQuery` - the `session.list` query parameters, also carrying the
/// session pagination cursor.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionsQuery {
    /// Maximum number of sessions to return. Defaults to the newest 50 sessions.
    pub limit: Option<u32>,
    /// Session order for the first page. Use desc for newest first or asc
    /// for oldest first.
    pub order: Option<SessionOrder>,
    /// Only sessions whose title contains this text, ignoring case. `%` and
    /// `_` act as wildcards.
    pub search: Option<String>,
    /// Filter by parent session: `Some(None)` is the literal `"null"`
    /// (return only root sessions).
    pub parentID: Option<Option<String>>,
    /// Filter by archive state. Use true to return only archived sessions or
    /// false to exclude them. Omit to include both.
    pub archived: Option<ArchivedFilter>,
    /// Only sessions whose directory is exactly this absolute path.
    pub directory: Option<String>,
    /// With project, only sessions at this path relative to the project directory.
    pub subpath: Option<String>,
    /// Opaque cursor from a previous page's cursor.next or cursor.previous.
    /// It carries that page's filters and order, so other filters are ignored.
    pub cursor: Option<String>,
}

impl SessionsQuery {
    /// Validation sketch for `SessionsQuery`.
    pub fn validate(&self) -> Result<(), String> {
        if self.cursor.is_some() && (self.order.is_some() || self.search.is_some()) {
            // The cursor carries the page's filters, so other filters are ignored.
            return Ok(());
        }
        if let Some(limit) = self.limit {
            if limit == 0 {
                return Err("limit must be a positive integer".to_string());
            }
        }
        Ok(())
    }
}

/// `SessionsResponse` cursor block.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionsCursor {
    pub previous: Option<String>,
    pub next: Option<String>,
}

/// `SessionsResponse`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionsResponse {
    pub data: Vec<JsonValue>,
    pub cursor: SessionsCursor,
}

/// `SessionStats.ToolMode`: "none" | "summary" | "detail".
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ToolMode {
    None,
    #[default]
    Summary,
    Detail,
}

impl ToolMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            ToolMode::None => "none",
            ToolMode::Summary => "summary",
            ToolMode::Detail => "detail",
        }
    }
}

/// `session.stats` query.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionStatsQuery {
    /// Start of the range in Unix milliseconds, inclusive. Defaults to the
    /// earliest recorded message.
    pub from: Option<f64>,
    /// End of the range in Unix milliseconds, exclusive. Defaults to now.
    pub to: Option<f64>,
    pub project: Option<String>,
    /// IANA time zone used to group activity by day. Defaults to UTC.
    pub timezone: Option<String>,
    /// How much tool usage to report: none, summary totals, or per-tool
    /// detail. Defaults to summary.
    pub tools: Option<ToolMode>,
}

/// `session.create` payload.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionCreatePayload {
    /// If a session with this ID already exists, it is returned unchanged,
    /// so retries are safe.
    pub id: Option<String>,
    pub parentID: Option<String>,
    pub title: Option<String>,
}

/// `session.update` payload.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionUpdatePayload {
    pub title: Option<String>,
    pub time_archived: Option<f64>,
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

fn endpoint(id: &str, method: &str, path: &str, summary: &str) -> Endpoint {
    Endpoint {
        id: id.to_string(),
        method: method.to_string(),
        path: path.to_string(),
        summary: summary.to_string(),
        description: String::new(),
    }
}

/// `makeSessionGroup(sessionLocationMiddleware, formLocationMiddleware)` -
/// the `server.session` group. Experimental routes carry
/// `Experimental: may change without compatibility guarantees` annotations
/// and live under `/api/experimental/...`.
pub fn makeSessionGroup() -> ApiGroup {
    let endpoints = vec![
        endpoint("session.list", "GET", "/api/session", "List sessions"),
        endpoint("experimental.session.stats", "GET", "/api/experimental/session/stats", "Get session statistics"),
        endpoint("session.create", "POST", "/api/session", "Create session"),
        endpoint("experimental.session.import", "POST", "/api/experimental/session/import", "Import session"),
        endpoint("experimental.session.export", "GET", "/api/experimental/session/:sessionID/export", "Export session"),
        endpoint("session.active", "GET", "/api/session/active", "List active sessions"),
        endpoint("session.get", "GET", "/api/session/:sessionID", "Get session"),
        endpoint("session.remove", "DELETE", "/api/session/:sessionID", "Remove session"),
        endpoint("session.fork", "POST", "/api/session/:sessionID/fork", "Fork session"),
        endpoint("session.switchAgent", "POST", "/api/session/:sessionID/agent", "Switch agent"),
        endpoint("session.switchModel", "POST", "/api/session/:sessionID/model", "Switch model"),
        endpoint("session.update", "PATCH", "/api/session/:sessionID", "Update session"),
        endpoint("session.move", "POST", "/api/session/:sessionID/move", "Move session"),
        endpoint("session.prompt", "POST", "/api/session/:sessionID/prompt", "Prompt session"),
        endpoint("session.command", "POST", "/api/session/:sessionID/command", "Run command"),
        endpoint("experimental.session.skill", "POST", "/api/experimental/session/:sessionID/skill", "Run skill"),
        endpoint("session.synthetic", "POST", "/api/session/:sessionID/synthetic", "Add synthetic message"),
        endpoint("session.shell", "POST", "/api/session/:sessionID/shell", "Run shell command"),
        endpoint("session.compact", "POST", "/api/session/:sessionID/compact", "Compact session"),
        endpoint("experimental.session.wait", "POST", "/api/experimental/session/:sessionID/wait", "Wait for idle"),
        endpoint("session.revert.stage", "POST", "/api/session/:sessionID/revert/stage", "Stage revert"),
        endpoint("session.revert.clear", "DELETE", "/api/session/:sessionID/revert", "Clear staged revert"),
        endpoint("session.revert.commit", "POST", "/api/session/:sessionID/revert/commit", "Commit staged revert"),
        endpoint("session.context", "GET", "/api/session/:sessionID/context", "Get session context"),
        endpoint("session.diff", "GET", "/api/session/:sessionID/diff", "Get session diff"),
        endpoint("session.inbox.list", "GET", "/api/session/:sessionID/inbox", "List inbox"),
        endpoint("session.inbox.cancel", "DELETE", "/api/session/:sessionID/inbox/:inboxID", "Cancel inbox item"),
        endpoint("session.inbox.update", "PATCH", "/api/session/:sessionID/inbox/:inboxID", "Update inbox item"),
        endpoint("experimental.session.instructions.entry.list", "GET", "/api/experimental/session/:sessionID/instructions/entry", "List instruction entries"),
        endpoint("experimental.session.instructions.entry.put", "PUT", "/api/experimental/session/:sessionID/instructions/entry", "Put instruction entry"),
        endpoint("experimental.session.instructions.entry.remove", "DELETE", "/api/experimental/session/:sessionID/instructions/entry/:entryID", "Remove instruction entry"),
        endpoint("session.generate", "POST", "/api/session/:sessionID/generate", "Generate response"),
        endpoint("experimental.session.log", "GET", "/api/experimental/session/:sessionID/log", "Get session log"),
        endpoint("session.interrupt", "POST", "/api/session/:sessionID/interrupt", "Interrupt session"),
        endpoint("session.background", "POST", "/api/session/:sessionID/background", "Move session to background"),
        endpoint("session.message.get", "GET", "/api/session/:sessionID/message/:messageID", "Get message"),
        endpoint("session.form.list", "GET", "/api/session/:sessionID/form", "List forms"),
        endpoint("session.form.create", "POST", "/api/session/:sessionID/form", "Create form"),
        endpoint("session.form.get", "GET", "/api/session/:sessionID/form/:formID", "Get form"),
        endpoint("session.form.reply", "POST", "/api/session/:sessionID/form/:formID/reply", "Reply to form"),
        endpoint("session.form.cancel", "DELETE", "/api/session/:sessionID/form/:formID", "Cancel form"),
        endpoint("session.environment", "PUT", "/api/session/:sessionID/environment", "Set environment"),
        endpoint("session.view", "POST", "/api/session/:sessionID/view", "Mark session viewed"),
    ];
    ApiGroup {
        id: "server.session".to_string(),
        title: "session".to_string(),
        description: "Session lifecycle, prompting, forms, and inbox routes.".to_string(),
        endpoints,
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
