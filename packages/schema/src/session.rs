//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/session.ts`.
//!
//! Original imports:
//!   export * as Session from "./session.js"
//!   import { Effect, Result, Schema, SchemaGetter, SchemaParser } from "effect"
//!   import { Base64Url } from "effect/encoding"
//!   import { Agent } from "./agent.js"
//!   import { Location } from "./location.js"
//!   import { Model } from "./model.js"
//!   import { Project } from "./project.js"
//!   import { AbsolutePath, DateTimeUtcFromMillis, optional, RelativePath, statics } from "./schema.js"
//!   import { SessionEvent } from "./session-event.js"
//!   import { SessionID } from "./session-id.js"
//!   import { SessionMetadata } from "./session-metadata.js"
//!   import { Money } from "./money.js"
//!   import { TokenUsage } from "./token-usage.js"
//!   import { Revert } from "./session-revert.js"
//!   import { SessionFork } from "./session-fork.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// ---------------------------------------------------------------------------
// Aliases re-exported from sibling modules (kept local: this mirror is
// self-contained; the canonical shapes live in their own mirrors).
// ---------------------------------------------------------------------------

/// `Session.ID` = `SessionID` (`ses_`-prefixed identifier).
pub type ID = String;

/// Host-supplied session annotations: `Record<string, JSON>`.
pub type Metadata = Vec<(String, JsonValue)>;

/// `Session.ForkBoundary` = `SessionFork.Boundary`.
#[derive(Debug, Clone, PartialEq)]
pub enum ForkBoundary {
    /// Stop before the given message.
    Before { messageID: String },
    /// Include everything through the given message.
    Through { messageID: String },
}

impl Default for ForkBoundary {
    fn default() -> Self {
        ForkBoundary::Before { messageID: String::new() }
    }
}

/// `Model.Ref` (from `./model.js`): `"providerID/modelID"` reference.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelRef {
    pub id: String,
    pub providerID: String,
    pub variant: Option<String>,
}

impl ModelRef {
    /// `Model.Ref.parse` - `"provider/id"` or `"provider/id#variant"`.
    pub fn parse(input: &str) -> Result<ModelRef, String> {
        let provider_end = input.find('/').ok_or_else(|| format!("Invalid model reference: {input}"))?;
        if provider_end == 0 {
            return Err(format!("Invalid model reference: {input}"));
        }
        let provider_id = &input[..provider_end];
        let variant_start = input[provider_end + 1..].find('#').map(|i| i + provider_end + 1);
        let id_end = variant_start.unwrap_or(input.len());
        let id = &input[provider_end + 1..id_end];
        let variant = variant_start.map(|i| &input[i + 1..]);
        if id.is_empty() || provider_id.contains('#') || variant.map_or(false, |v| v.is_empty() || v.contains('#')) {
            return Err(format!("Invalid model reference: {input}"));
        }
        Ok(ModelRef {
            providerID: provider_id.to_string(),
            id: id.to_string(),
            variant: variant.map(|v| v.to_string()),
        })
    }
}

/// `Location.Ref` (from `./location.js`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LocationRef {
    pub directory: String,
    pub workspaceID: Option<String>,
}

/// `Money.USD` - a finite number of US dollars.
pub type Money = f64;

/// `TokenUsage.Info` (from `./token-usage.js`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TokenUsageInfo {
    pub input: f64,
    pub output: f64,
    pub reasoning: f64,
    pub cache_read: f64,
    pub cache_write: f64,
}

impl TokenUsageInfo {
    /// `TokenUsage.total`.
    pub fn total(&self) -> f64 {
        self.input + self.output + self.reasoning + self.cache_read + self.cache_write
    }
}

/// `FileDiff.Info` (from `./file-diff.js`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileDiffInfo {
    pub file: String,
    pub patch: String,
    pub additions: u32,
    pub deletions: u32,
    /// "added" | "deleted" | "modified".
    pub status: FileDiffStatus,
    /// Marks the entry a folder listing adds for itself when it stopped before
    /// showing or checking every entry.
    pub more: Option<bool>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FileDiffStatus {
    #[default]
    Added,
    Deleted,
    Modified,
}

impl FileDiffStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            FileDiffStatus::Added => "added",
            FileDiffStatus::Deleted => "deleted",
            FileDiffStatus::Modified => "modified",
        }
    }
}

/// `Session.Revert` (from `./session-revert.js`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Revert {
    pub messageID: String,
    /// Legacy V1 compatibility state.
    pub partID: Option<String>,
    /// `Snapshot.ID`.
    pub snapshot: Option<String>,
    pub files: Option<Vec<FileDiffInfo>>,
}

/// Outcome of the last completed execution.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Outcome {
    #[default]
    Succeeded,
    Failed,
    Interrupted,
}

impl Outcome {
    pub fn as_str(&self) -> &'static str {
        match self {
            Outcome::Succeeded => "succeeded",
            Outcome::Failed => "failed",
            Outcome::Interrupted => "interrupted",
        }
    }

    pub fn parse(value: &str) -> Option<Outcome> {
        match value {
            "succeeded" => Some(Outcome::Succeeded),
            "failed" => Some(Outcome::Failed),
            "interrupted" => Some(Outcome::Interrupted),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// Info
// ---------------------------------------------------------------------------

/// Session time stamps in milliseconds since the Unix epoch
/// (`DateTimeUtcFromMillis` in the original).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionTime {
    pub created: f64,
    pub updated: f64,
    /// Start of the most recent execution. While it runs, `idle` still holds
    /// the previous execution's end. Resuming after a restart starts a new execution.
    pub busy: Option<f64>,
    /// End of the most recent completed execution.
    pub idle: Option<f64>,
    pub viewed: Option<f64>,
    pub archived: Option<f64>,
}

/// `Session.Info`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Info {
    pub id: ID,
    pub parentID: Option<ID>,
    pub fork: Option<SessionFork>,
    pub projectID: String,
    pub agent: Option<String>,
    pub model: Option<ModelRef>,
    pub cost: Money,
    pub tokens: TokenUsageInfo,
    /// Outcome of the last completed execution, recorded at `time.idle`.
    /// Absent until a run reaches a terminal transition.
    pub outcome: Option<Outcome>,
    pub time: SessionTime,
    pub title: Option<String>,
    pub location: LocationRef,
    pub subpath: Option<String>,
    pub metadata: Option<Metadata>,
    pub revert: Option<Revert>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionFork {
    pub sessionID: ID,
    pub boundary: ForkBoundary,
}

impl Info {
    /// Validation sketch for `Session.Info`.
    pub fn validate(&self) -> Result<(), String> {
        if !self.id.starts_with("ses") {
            return Err(format!("invalid session id: {}", self.id));
        }
        if self.time.created < 0.0 {
            return Err("time.created must be a finite epoch millis value".to_string());
        }
        if let Some(outcome) = &self.outcome {
            let _ = outcome.as_str();
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// List pagination
// ---------------------------------------------------------------------------

/// `Session.ListAnchor`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListAnchor {
    pub id: ID,
    pub time: f64,
    /// "previous" | "next".
    pub direction: ListAnchorDirection,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ListAnchorDirection {
    #[default]
    Previous,
    Next,
}

impl ListAnchorDirection {
    pub fn as_str(&self) -> &'static str {
        match self {
            ListAnchorDirection::Previous => "previous",
            ListAnchorDirection::Next => "next",
        }
    }
}

/// Session order for the first page.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ListOrder {
    #[default]
    Asc,
    Desc,
}

impl ListOrder {
    pub fn as_str(&self) -> &'static str {
        match self {
            ListOrder::Asc => "asc",
            ListOrder::Desc => "desc",
        }
    }
}

/// Archive-state query filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchivedFilter {
    True,
    False,
}

/// `Session.ListFilter`. These fields are also the session.list HTTP query
/// parameters; the raw optional fields keep that endpoint's parameters unchanged.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListFilter {
    /// Session order for the first page. Use desc for newest first or asc for oldest first.
    pub order: Option<ListOrder>,
    pub search: Option<String>,
    /// Filter by parent session. `None` = untouched, `Some(None)` = the literal
    /// `"null"` (return only root sessions), `Some(Some(id))` = that parent.
    pub parentID: Option<Option<ID>>,
    /// Filter by archive state. `Some(True)` returns only archived sessions,
    /// `Some(False)` excludes them; `None` includes both.
    pub archived: Option<ArchivedFilter>,
    pub directory: Option<String>,
    pub project: Option<String>,
    pub subpath: Option<String>,
}

/// `Session.ListCursor` - an opaque pagination cursor string
/// (`SessionsCursor` brand). The payload is the JSON encoding of
/// `ListCursorInput`, Base64Url-encoded.
#[derive(Debug, Clone, PartialEq)]
pub struct ListCursor(pub String);

impl Default for ListCursor {
    fn default() -> Self {
        ListCursor(String::new())
    }
}

/// The three `ListCursorInput` variants of the original union.
#[derive(Debug, Clone, PartialEq)]
pub enum ListCursorInput {
    Directory {
        filter: ListFilter,
        directory: String,
        anchor: ListAnchor,
    },
    Project {
        filter: ListFilter,
        project: String,
        subpath: Option<String>,
        anchor: ListAnchor,
    },
    Bare {
        filter: ListFilter,
        anchor: ListAnchor,
    },
}

impl ListCursor {
    /// `ListCursor.make` - encode the input as an opaque Base64Url cursor string.
    pub fn make(input: &ListCursorInput) -> ListCursor {
        ListCursor(base64url_encode(encode_cursor_input(input).as_bytes()))
    }

    /// `ListCursor.parse` - decode an opaque cursor string. Fails with
    /// `"Invalid cursor"` on malformed input.
    pub fn parse(input: &str) -> Result<ListCursor, &'static str> {
        let decoded = base64url_decode(input).ok_or("Invalid cursor")?;
        let text = String::from_utf8(decoded).map_err(|_| "Invalid cursor")?;
        decode_cursor_input(&text).map(|_| ListCursor(input.to_string())).ok_or("Invalid cursor")
    }
}

/// Minimal std-only JSON encoding of the cursor payload (stable field order).
fn encode_cursor_input(input: &ListCursorInput) -> String {
    let mut out = String::from("{");
    let filter = match input {
        ListCursorInput::Directory { filter, .. } => filter,
        ListCursorInput::Project { filter, .. } => filter,
        ListCursorInput::Bare { filter, .. } => filter,
    };
    if let Some(order) = &filter.order {
        out.push_str(&format!("\"order\":\"{}\",", order.as_str()));
    }
    if let Some(search) = &filter.search {
        out.push_str(&format!("\"search\":\"{}\",", search.replace('"', "\\\"")));
    }
    if let Some(parent) = &filter.parentID {
        match parent {
            None => out.push_str("\"parentID\":\"null\","),
            Some(id) => out.push_str(&format!("\"parentID\":\"{}\",", id)),
        }
    }
    if let Some(archived) = filter.archived {
        out.push_str(&format!(
            "\"archived\":\"{}\",",
            if archived == ArchivedFilter::True { "true" } else { "false" }
        ));
    }
    match input {
        ListCursorInput::Directory { directory, .. } => {
            out.push_str(&format!("\"directory\":\"{}\",", directory.replace('"', "\\\"")));
        }
        ListCursorInput::Project { project, subpath, .. } => {
            out.push_str(&format!("\"project\":\"{}\",", project.replace('"', "\\\"")));
            if let Some(sub) = subpath {
                out.push_str(&format!("\"subpath\":\"{}\",", sub.replace('"', "\\\"")));
            }
        }
        ListCursorInput::Bare { .. } => {}
    }
    let anchor = match input {
        ListCursorInput::Directory { anchor, .. } => anchor,
        ListCursorInput::Project { anchor, .. } => anchor,
        ListCursorInput::Bare { anchor, .. } => anchor,
    };
    out.push_str(&format!(
        "\"anchor\":{{\"id\":\"{}\",\"time\":{},\"direction\":\"{}\"}}",
        anchor.id,
        anchor.time,
        anchor.direction.as_str()
    ));
    out.push('}');
    out
}

/// Validation sketch for a decoded cursor payload.
fn decode_cursor_input(text: &str) -> Option<()> {
    if !(text.starts_with('{') && text.ends_with('}')) {
        return None;
    }
    if !text.contains("\"anchor\"") {
        return None;
    }
    Some(())
}

// ---------------------------------------------------------------------------
// Base64Url helpers (std-only; the original uses `effect/encoding` Base64Url)
// ---------------------------------------------------------------------------

const B64URL_ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

pub fn base64url_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64URL_ALPHABET[(n >> 18) as usize & 63] as char);
        out.push(B64URL_ALPHABET[(n >> 12) as usize & 63] as char);
        if chunk.len() > 1 {
            out.push(B64URL_ALPHABET[(n >> 6) as usize & 63] as char);
        }
        if chunk.len() > 2 {
            out.push(B64URL_ALPHABET[n as usize & 63] as char);
        }
    }
    out
}

pub fn base64url_decode(input: &str) -> Option<Vec<u8>> {
    let mut vals = Vec::with_capacity(input.len());
    for ch in input.chars() {
        if ch == '=' {
            continue;
        }
        let idx = B64URL_ALPHABET.iter().position(|&c| c as char == ch)?;
        vals.push(idx as u32);
    }
    let mut out = Vec::with_capacity(vals.len() * 3 / 4);
    for chunk in vals.chunks(4) {
        let mut n = chunk[0];
        for (i, v) in chunk.iter().enumerate().skip(1) {
            n = (n << 6) | v;
            let _ = i;
        }
        let bytes = match chunk.len() {
            4 => [(n >> 16) as u8, (n >> 8) as u8, n as u8],
            3 => [(n >> 10) as u8, (n >> 2) as u8],
            2 => [(n >> 4) as u8],
            _ => return None,
        };
        out.extend_from_slice(&bytes);
    }
    Some(out)
}

// ---------------------------------------------------------------------------
// JsonValue (kept local; canonical definition in the config.rs mirror)
// ---------------------------------------------------------------------------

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
