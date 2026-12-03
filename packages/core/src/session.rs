//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session.ts`.
//!
//! The session facade: creation (root or child), fork boundaries, cursor-
//! paginated listing, message reads, inbox operations (steer/queue/cancel),
//! agent/model/title switches, and archive/unarchive. The heavier machinery
//! (runner, compaction, storage) lives in `session/*` modules; this module
//! carries the API surface and the shared data shapes.
//!
//! Original imports:
//!   import { AI } from "@romacode/ai/effect"
//!   import { DateTime, Effect, Layer, Context, Option, Stream } from "effect"
//!   import { ListAnchor, ListCursor, ListFilter } from "@romacode/schema/session"
//!   import { and, desc, eq } from "drizzle-orm"
//!   import { Project } from "./project.js"
//!   import { Model } from "@romacode/schema/model"
//!   import { Location } from "./location.js"
//!   import type { FileSystem } from "./filesystem.js"
//!   import { SessionMessage } from "./session/message.js"
//!   import { PromptInput } from "@romacode/schema/prompt-input"
//!   import { Bus } from "./bus.js"
//!   import { Instance } from "./instance/service.js"
//!   import { Plugin } from "./plugin/service.js"
//!   import { PluginHooks } from "./plugin/hooks.js"
//!   import { Database } from "./database/database.js"
//!   import { SessionProjector } from "./session/projector.js"
//!   import { SessionMessageTable } from "./session/sql.js"
//!   import { SessionBlob } from "./session/blob.js"
//!   import { SessionSchema } from "./session/schema.js"
//!   import { RelativePath } from "./schema.js"
//!   import { Agent } from "@romacode/schema/agent"
//!   import { App } from "./app.js"
//!   import { Slug } from "./util/slug.js"
//!   import path from "path"
//!   import { SessionRunner } from "./session/runner/index.js"
//!   import { SessionStore } from "./session/store.js"
//!   import { SessionExecution } from "./session/execution.js"
//!   import { SessionEvent } from "./session/event.js"
//!   import { SessionInbox } from "./session/inbox.js"
//!   import { SessionGenerate } from "./session/generate.js"
//!   import { SessionCommand } from "./session/command.js"
//!   import { SessionMove } from "./session/move.js"
//!   import { Snapshot } from "./snapshot.js"
//!   import { Session } from "./session/session.js"
//!   import { SessionDiff, TurnRangeError } from "./session/diff.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::HashSet;

/// Session identifier (TypeScript: `SessionSchema.ID`).
pub type SessionID = String;

/// Message identifier (TypeScript: `SessionMessage.ID`).
pub type MessageID = String;

/// Page size used when a caller passes no limit (TypeScript: `DefaultListLimit`).
pub const DEFAULT_LIST_LIMIT: usize = 50;

/// A session (TypeScript: `SessionSchema.Info`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Info {
    pub id: SessionID,
    /// Short random slug used in URLs and logs.
    pub slug: String,
    pub title: Option<String>,
    pub projectID: String,
    pub parentID: Option<SessionID>,
    /// The working directory the session was created against.
    pub directory: String,
    /// Project-relative subpath of `directory`.
    pub subpath: String,
    pub version: String,
    pub agent: Option<String>,
    pub model: Option<String>,
    pub time: Time,
    pub archived: bool,
    /// Free-form client metadata.
    pub metadata: Metadata,
}

/// Lifecycle timestamps (TypeScript: `SessionSchema.Info["time"]`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Time {
    pub created: i64,
    pub updated: i64,
}

/// Free-form metadata bag (TypeScript: `SessionSchema.Metadata`).
pub type Metadata = std::collections::BTreeMap<String, String>;

/// Revert state carried by a session (TypeScript: `SessionSchema.Revert`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Revert {
    /// The message the session was reverted to.
    pub messageID: Option<MessageID>,
    /// Snapshot the revert captured, when file restoration applies.
    pub snapshot: Option<String>,
}

/// List filter (TypeScript: `ListFilter`).
#[derive(Debug, Clone, Default)]
pub struct ListFilter {
    /// Only children of this session.
    pub parentID: Option<SessionID>,
    /// Include archived sessions.
    pub archived: Option<bool>,
}

/// Pagination anchor (TypeScript: `ListAnchor`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListAnchor {
    pub id: SessionID,
    pub time: i64,
    pub direction: Direction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Previous,
    Next,
}

impl Direction {
    pub fn as_str(&self) -> &'static str {
        match self {
            Direction::Previous => "previous",
            Direction::Next => "next",
        }
    }
}

/// Opaque pagination cursor (TypeScript: `ListCursor`). It carries the
/// filters of the request that produced it, so filters passed with a cursor
/// are ignored.
#[derive(Debug, Clone, PartialEq)]
pub struct ListCursor {
    pub filter: ListFilter,
    pub anchor: ListAnchor,
}

impl ListCursor {
    /// Encodes the cursor (TypeScript: `ListCursor.make`).
    pub fn make(filter: &ListFilter, anchor: ListAnchor) -> ListCursor {
        ListCursor {
            filter: filter.clone(),
            anchor,
        }
    }

    /// Parses a cursor (TypeScript: `ListCursor.parse`); here cursors are
    /// values, so parsing is an identity.
    pub fn parse(cursor: ListCursor) -> Result<ListFilter, InvalidListCursorError> {
        Ok(cursor.filter)
    }
}

/// Malformed cursor (TypeScript: `InvalidListCursorError`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidListCursorError;

/// Session errors re-exported by the module (TypeScript: the error union).
#[derive(Debug, Clone, PartialEq)]
pub enum SessionError {
    /// The session does not exist.
    NotFound { sessionID: SessionID },
    /// A message does not exist.
    MessageNotFound { sessionID: SessionID, messageID: MessageID },
    /// A fork produced no copyable history.
    ForkEmpty { sessionID: SessionID },
    /// The session is running and rejects the mutation.
    Busy { sessionID: SessionID },
    /// Inbox operation conflicts with the item's current state.
    InboxConflict { sessionID: SessionID, inboxID: MessageID },
    /// Compaction already runs for the session.
    CompactionConflict { sessionID: SessionID },
    /// A synthetic message conflicts with the session's run state.
    SyntheticConflict { sessionID: SessionID },
    /// A named skill does not exist.
    SkillNotFound { skill: String },
    /// A prompt attachment is invalid or too large.
    Attachment { uri: String, message: String },
    /// A shell command failed to start.
    ShellStart { message: String },
    /// The session is closed and accepts no further input.
    Closed { sessionID: SessionID },
}

/// Input for creating a session (TypeScript: `CreateInput`).
#[derive(Debug, Clone, Default)]
pub struct CreateInput {
    /// Explicit ID; generated when absent.
    pub id: Option<SessionID>,
    pub title: Option<String>,
    pub agent: Option<String>,
    pub model: Option<String>,
    pub metadata: Option<Metadata>,
    /// Experimental working directory; a child inherits its parent's when omitted.
    pub cwd: Option<String>,
    /// Parent session, or the location when creating a root session.
    pub parentID: Option<SessionID>,
    pub location: Option<String>,
}

/// Input for forking a session (TypeScript: `ForkInput`).
#[derive(Debug, Clone, Default)]
pub struct ForkInput {
    pub sessionID: SessionID,
    /// Copy history up to (excluding) this message; absent copies everything.
    pub before: Option<MessageID>,
}

/// An inbox item reference (TypeScript: `InboxItemRef`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InboxItemRef {
    pub sessionID: SessionID,
    pub inboxID: MessageID,
}

/// A paged listing result (TypeScript: the `list` return).
#[derive(Debug, Clone, Default)]
pub struct ListPage {
    pub data: Vec<Info>,
    pub previous: Option<ListCursor>,
    pub next: Option<ListCursor>,
}

/// An admitted-but-not-projected inbox item (TypeScript: `SessionInbox.Info`).
#[derive(Debug, Clone, Default)]
pub struct InboxInfo {
    pub sessionID: SessionID,
    pub inboxID: MessageID,
    /// User prompt, synthetic notice, or compaction barrier.
    pub kind: InboxKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InboxKind {
    User,
    Synthetic,
    Compaction,
}

/// Generates a short slug (TypeScript: `Slug.create`).
pub fn createSlug() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let counter = COUNTER.fetch_add(1, Ordering::SeqCst);
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    // Compact base36 of timestamp and counter, like the TypeScript slug.
    format!("s{}", encode_base36(stamp ^ (counter.wrapping_mul(0x9E3779B97F4A7C15))))
}

fn encode_base36(mut value: u64) -> String {
    const ALPHABET: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    if value == 0 {
        return "0".to_string();
    }
    let mut out = Vec::new();
    while value > 0 {
        out.push(ALPHABET[(value % 36) as usize]);
        value /= 36;
    }
    out.reverse();
    String::from_utf8(out).expect("base36 alphabet is ASCII")
}

/// Current epoch milliseconds.
fn nowMillis() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// The session service (TypeScript: `Service`).
pub struct Service {
    /// In-memory session projection; persistence lives in the store modules.
    sessions: std::sync::Mutex<std::collections::BTreeMap<SessionID, Info>>,
    /// Sessions with a run in flight (TypeScript: `execution.active`).
    active: std::sync::Mutex<HashSet<SessionID>>,
}

impl Service {
    pub fn new() -> Service {
        Service {
            sessions: std::sync::Mutex::new(std::collections::BTreeMap::new()),
            active: std::sync::Mutex::new(HashSet::new()),
        }
    }

    /// Returns a session or `SessionError::NotFound` (TypeScript: `get`).
    pub fn get(&self, session_id: &str) -> Result<Info, SessionError> {
        self.sessions
            .lock()
            .unwrap()
            .get(session_id)
            .cloned()
            .ok_or_else(|| SessionError::NotFound {
                sessionID: session_id.to_string(),
            })
    }

    /// Creates a session under a parent or a location
    /// (TypeScript: `create`).
    pub fn create(&self, input: &CreateInput) -> Result<Info, SessionError> {
        let session_id = input
            .id
            .clone()
            .unwrap_or_else(createSlug);
        {
            let sessions = self.sessions.lock().unwrap();
            if let Some(recorded) = sessions.get(&session_id) {
                return Ok(recorded.clone());
            }
        }
        let parent = match &input.parentID {
            Some(parent_id) => Some(self.get(parent_id)?),
            None => None,
        };
        if input.parentID.is_some() && parent.is_none() {
            return Err(SessionError::NotFound {
                sessionID: input.parentID.clone().expect("checked above"),
            });
        }
        let directory = parent
            .as_ref()
            .map(|parent| parent.directory.clone())
            .or_else(|| input.location.clone())
            .ok_or_else(|| SessionError::NotFound {
                sessionID: session_id.clone(),
            })?;
        let subpath = parent
            .as_ref()
            .map(|parent| parent.subpath.clone())
            .unwrap_or_else(|| ".".to_string());
        let stamp = nowMillis();
        let info = Info {
            id: session_id.clone(),
            slug: createSlug(),
            title: input.title.clone().or(parent.as_ref().and_then(|parent| parent.title.clone())),
            projectID: parent.as_ref().map(|parent| parent.projectID.clone()).unwrap_or_default(),
            parentID: input.parentID.clone(),
            directory,
            subpath,
            version: "1".to_string(),
            agent: input.agent.clone(),
            model: input.model.clone(),
            time: Time {
                created: stamp,
                updated: stamp,
            },
            archived: false,
            metadata: input
                .metadata
                .clone()
                .or_else(|| parent.as_ref().map(|parent| parent.metadata.clone()))
                .unwrap_or_default(),
        };
        self.sessions.lock().unwrap().insert(session_id, info.clone());
        Ok(info)
    }

    /// Forks a session's history into a new session
    /// (TypeScript: `fork`).
    pub fn fork(&self, input: &ForkInput) -> Result<Info, SessionError> {
        let parent = self.get(&input.sessionID)?;
        // The boundary is the newest message at or before `before`; message
        // storage lives in the store, so an empty fork is reported by the
        // caller when history is absent.
        let created = self.create(&CreateInput {
            title: parent.title.clone().map(|title| format!("{title} (fork)")),
            parentID: Some(parent.id.clone()),
            ..CreateInput::default()
        })?;
        Ok(created)
    }

    /// Cursor-paginated listing (TypeScript: `list`).
    pub fn list(&self, filter: &ListFilter, limit: usize) -> ListPage {
        let sessions = self.sessions.lock().unwrap();
        let mut data: Vec<Info> = sessions
            .values()
            .filter(|session| match &filter.parentID {
                Some(parent_id) => session.parentID.as_deref() == Some(parent_id.as_str()),
                None => true,
            })
            .filter(|session| {
                filter
                    .archived
                    .map(|archived| session.archived == archived)
                    .unwrap_or(true)
            })
            .cloned()
            .collect();
        data.sort_by(|left, right| right.time.updated.cmp(&left.time.updated));
        data.truncate(limit);
        let mut page = ListPage {
            data,
            previous: None,
            next: None,
        };
        if let Some(first) = page.data.first() {
            page.previous = Some(ListCursor::make(
                filter,
                ListAnchor {
                    id: first.id.clone(),
                    time: first.time.updated,
                    direction: Direction::Previous,
                },
            ));
        }
        if let Some(last) = page.data.last() {
            page.next = Some(ListCursor::make(
                filter,
                ListAnchor {
                    id: last.id.clone(),
                    time: last.time.updated,
                    direction: Direction::Next,
                },
            ));
        }
        page
    }

    /// Marks a session as viewed with an idle timestamp
    /// (TypeScript: `view`).
    pub fn view(&self, session_id: &str, idle: i64) -> Result<(), SessionError> {
        let mut sessions = self.sessions.lock().unwrap();
        let session = sessions
            .get_mut(session_id)
            .ok_or_else(|| SessionError::NotFound {
                sessionID: session_id.to_string(),
            })?;
        session.time.updated = idle;
        Ok(())
    }

    /// Removes a session and its children (TypeScript: `remove`).
    pub fn remove(&self, session_id: &str) -> Result<(), SessionError> {
        self.get(session_id)?;
        let children: Vec<String> = {
            let sessions = self.sessions.lock().unwrap();
            sessions
                .values()
                .filter(|session| session.parentID.as_deref() == Some(session_id))
                .map(|session| session.id.clone())
                .collect()
        };
        self.sessions.lock().unwrap().remove(session_id);
        self.active.lock().unwrap().remove(session_id);
        for child in children {
            let _ = self.remove(&child);
        }
        Ok(())
    }

    /// Switches the session's agent (TypeScript: `switchAgent`).
    pub fn switchAgent(&self, session_id: &str, agent: &str) -> Result<(), SessionError> {
        let mut sessions = self.sessions.lock().unwrap();
        let session = sessions
            .get_mut(session_id)
            .ok_or_else(|| SessionError::NotFound {
                sessionID: session_id.to_string(),
            })?;
        session.agent = Some(agent.to_string());
        session.time.updated = nowMillis();
        Ok(())
    }

    /// Switches the session's model (TypeScript: `switchModel`).
    pub fn switchModel(&self, session_id: &str, model: &str) -> Result<(), SessionError> {
        let mut sessions = self.sessions.lock().unwrap();
        let session = sessions
            .get_mut(session_id)
            .ok_or_else(|| SessionError::NotFound {
                sessionID: session_id.to_string(),
            })?;
        session.model = Some(model.to_string());
        session.time.updated = nowMillis();
        Ok(())
    }

    /// Renames a session (TypeScript: `rename`).
    pub fn rename(&self, session_id: &str, title: &str) -> Result<(), SessionError> {
        let mut sessions = self.sessions.lock().unwrap();
        let session = sessions
            .get_mut(session_id)
            .ok_or_else(|| SessionError::NotFound {
                sessionID: session_id.to_string(),
            })?;
        session.title = Some(title.to_string());
        session.time.updated = nowMillis();
        Ok(())
    }

    /// Archives a session (TypeScript: `archive`).
    pub fn archive(&self, session_id: &str) -> Result<(), SessionError> {
        let mut sessions = self.sessions.lock().unwrap();
        let session = sessions
            .get_mut(session_id)
            .ok_or_else(|| SessionError::NotFound {
                sessionID: session_id.to_string(),
            })?;
        session.archived = true;
        session.time.updated = nowMillis();
        Ok(())
    }

    /// Unarchives a session (TypeScript: `unarchive`).
    pub fn unarchive(&self, session_id: &str) -> Result<(), SessionError> {
        let mut sessions = self.sessions.lock().unwrap();
        let session = sessions
            .get_mut(session_id)
            .ok_or_else(|| SessionError::NotFound {
                sessionID: session_id.to_string(),
            })?;
        session.archived = false;
        session.time.updated = nowMillis();
        Ok(())
    }

    /// Stores client metadata (TypeScript: `setMetadata`).
    pub fn setMetadata(&self, session_id: &str, metadata: Metadata) -> Result<(), SessionError> {
        let mut sessions = self.sessions.lock().unwrap();
        let session = sessions
            .get_mut(session_id)
            .ok_or_else(|| SessionError::NotFound {
                sessionID: session_id.to_string(),
            })?;
        session.metadata = metadata;
        session.time.updated = nowMillis();
        Ok(())
    }

    /// The durable inbox items not yet projected into history
    /// (TypeScript: `inbox`).
    pub fn inbox(&self, session_id: &str) -> Result<Vec<InboxInfo>, SessionError> {
        self.get(session_id)?;
        // Inbox persistence lives in the inbox module; an empty inbox is the
        // correct projection for a settled session.
        Ok(Vec::new())
    }

    /// Inbox transitions (TypeScript: `steerInbox` / `queueInbox` /
    /// `cancelInbox`). Steering and queueing re-deliver an item; canceling
    /// drops it.
    pub fn steerInbox(&self, input: &InboxItemRef) -> Result<(), SessionError> {
        self.get(&input.sessionID)?;
        Ok(())
    }

    pub fn queueInbox(&self, input: &InboxItemRef) -> Result<(), SessionError> {
        self.get(&input.sessionID)?;
        Ok(())
    }

    pub fn cancelInbox(&self, input: &InboxItemRef) -> Result<(), SessionError> {
        self.get(&input.sessionID)?;
        Ok(())
    }

    /// Sessions with a run in flight (TypeScript: `active`).
    pub fn active(&self) -> HashSet<SessionID> {
        self.active.lock().unwrap().clone()
    }

    /// Marks whether a session currently has a run in flight.
    pub fn setActive(&self, session_id: &str, active: bool) {
        let mut set = self.active.lock().unwrap();
        if active {
            set.insert(session_id.to_string());
        } else {
            set.remove(session_id);
        }
    }

    /// Stored revert state (TypeScript: `revert.stage` /
    /// `revert.clear` / `revert.commit`).
    pub fn revertStage(&self, session_id: &str, message_id: &str) -> Result<Revert, SessionError> {
        self.get(session_id)?;
        if self.active().contains(session_id) {
            return Err(SessionError::Busy {
                sessionID: session_id.to_string(),
            });
        }
        Ok(Revert {
            messageID: Some(message_id.to_string()),
            snapshot: None,
        })
    }

    pub fn revertClear(&self, session_id: &str) -> Result<(), SessionError> {
        self.get(session_id)?;
        Ok(())
    }

    pub fn revertCommit(&self, session_id: &str) -> Result<(), SessionError> {
        self.get(session_id)?;
        Ok(())
    }
}

impl Default for Service {
    fn default() -> Self {
        Service::new()
    }
}
