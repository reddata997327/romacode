//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/session-error.ts`.
//!
// Original imports:
//   import { Session } from "@romacode/core/session"
//   import type { Snapshot } from "@romacode/core/snapshot"
//   import { Skill } from "@romacode/core/skill"
//   import { MessageNotFoundError, SessionNotFoundError, SkillLoadError, UnknownError } from "@romacode/protocol/errors"
//   import { Effect } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Core-side error inputs, mirroring the tagged errors the original catches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionNotFoundErrorInput {
    pub session_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageNotFoundErrorInput {
    pub session_id: String,
    pub message_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillLoadErrorInput {
    pub skill: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageDecodeErrorInput {
    pub session_id: String,
    pub message_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotErrorInput {
    pub cause: String,
}

/// Protocol-side error outputs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtocolError {
    pub code: &'static str,
    pub session_id: Option<String>,
    pub message_id: Option<String>,
    pub skill: Option<String>,
    pub message: String,
    /// Log reference (`err_xxxxxxxx`) for unknown errors.
    pub reference: Option<String>,
}

type Result<T> = std::result::Result<T, ProtocolError>;

/// `crypto.randomUUID().slice(0, 8)` stand-in, deterministic per call site via
/// a monotonic counter (std-only).
pub fn short_error_ref() -> String {
    use std::sync::atomic::{AtomicU32, Ordering};
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("err_{:08x}", n as u64 ^ 0xDEADBEEF)
}

/// `missingSession`: core `Session.NotFoundError` to protocol `SessionNotFoundError`.
pub fn missingSession(error: &SessionNotFoundErrorInput) -> ProtocolError {
    ProtocolError {
        code: "SessionNotFoundError",
        session_id: Some(error.session_id.clone()),
        message_id: None,
        skill: None,
        message: format!("Session not found: {}", error.session_id),
        reference: None,
    }
}

/// `skillLoadFailed`: core `Skill.LoadError` to protocol `SkillLoadError`.
pub fn skillLoadFailed(error: &SkillLoadErrorInput) -> ProtocolError {
    ProtocolError {
        code: "SkillLoadError",
        session_id: None,
        message_id: None,
        skill: Some(error.skill.clone()),
        message: error.message.clone(),
        reference: None,
    }
}

/// `missingMessage`: core `Session.MessageNotFoundError` to protocol
/// `MessageNotFoundError`.
pub fn missingMessage(error: &MessageNotFoundErrorInput) -> ProtocolError {
    ProtocolError {
        code: "MessageNotFoundError",
        session_id: Some(error.session_id.clone()),
        message_id: Some(error.message_id.clone()),
        skill: None,
        message: format!("Message not found: {}", error.message_id),
        reference: None,
    }
}

/// `failedMessageDecode`: log with an annotation set, then fail with an
/// `UnknownError` carrying a short log reference. The original returns
/// `Effect.logError(...).pipe(Effect.andThen(Effect.fail(...)))`; the port
/// performs the logging directly and returns the failure.
pub fn failedMessageDecode(error: &MessageDecodeErrorInput) -> Result<()> {
    let reference = short_error_ref();
    eprintln!(
        "failed to decode session message {{ ref: {reference}, sessionID: {}, messageID: {} }}",
        error.session_id, error.message_id
    );
    Err(unknown_error(reference))
}

/// `failedSnapshot(operation, sessionID)`: snapshot repositories are host state
/// clients cannot repair, so surface only a log reference.
pub fn failedSnapshot(operation: &str, session_id: &str, error: &SnapshotErrorInput) -> Result<()> {
    let reference = short_error_ref();
    eprintln!("failed to {operation} {{ cause: {} }}", error.cause);
    eprintln!("{{ ref: {reference}, sessionID: {session_id} }}");
    Err(unknown_error(reference))
}

fn unknown_error(reference: String) -> ProtocolError {
    ProtocolError {
        code: "UnknownError",
        session_id: None,
        message_id: None,
        skill: None,
        message: "Unexpected server error. Check server logs for details.".to_string(),
        reference: Some(reference),
    }
}
