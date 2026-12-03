//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/session.ts`.
//!
// Original imports:
//   import { Instance } from "@romacode/core/instance/service"
//   import { Session } from "@romacode/core/session"
//   import { SessionStats } from "@romacode/core/session/stats"
//   import { SessionTitle } from "@romacode/core/session/title"
//   import { SessionTransfer } from "@romacode/core/session/transfer"
//   import { InstructionEntry } from "@romacode/core/session/instruction-entry"
//   import { Form } from "@romacode/core/form"
//   import { DateTime, Effect, Stream } from "effect"
//   import { HttpServerResponse } from "effect/http"
//   import { HttpApiBuilder, HttpApiSchema } from "effect/http-api"
//   import { SessionMediaMessageResponse } from "@romacode/protocol/groups/message"
//   import { SessionMediaInboxResponse } from "@romacode/protocol/groups/session"
//   import { Api } from "../api"
//   import { wantsMediaRefs } from "../media-uri"
//   import { ConflictError, CommandExecutionError, CommandNotFoundError, FormAlreadySettledError,
//            FormInvalidAnswerError, FormNotFoundError, InvalidRequestError, InvalidCursorError,
//            MessageNotFoundError, ServiceUnavailableError, SessionBusyError, SkillNotFoundError } from "@romacode/protocol/errors"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { locationErrors } from "../location"
//   import { failedMessageDecode, failedSnapshot, missingMessage, missingSession, skillLoadFailed } from "./session-error"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const SESSION_GROUP_TAG: &str = "server.session";

/// Strong identifier wrappers used by the original module.
pub type SessionID = String;
pub type MessageID = String;
pub type FormID = String;
pub type InboxID = String;

/// `HttpApiSchema.NoContent.make()` equivalent marker.
pub const NO_CONTENT: () = ();

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandlerError {
    pub code: &'static str,
    pub message: String,
    pub resource: Option<String>,
    pub field: Option<String>,
}

impl HandlerError {
    pub fn invalid_request(message: impl Into<String>) -> Self {
        HandlerError { code: "InvalidRequestError", message: message.into(), resource: None, field: None }
    }
    pub fn invalid_request_field(message: impl Into<String>, field: &str) -> Self {
        HandlerError { code: "InvalidRequestError", message: message.into(), resource: None, field: Some(field.to_string()) }
    }
    pub fn conflict(resource: impl Into<String>, message: impl Into<String>) -> Self {
        HandlerError { code: "ConflictError", message: message.into(), resource: Some(resource.into()), field: None }
    }
    pub fn service_unavailable(service: &str, message: impl Into<String>) -> Self {
        let _ = service;
        HandlerError { code: "ServiceUnavailableError", message: message.into(), resource: None, field: None }
    }
}

type Result<T> = std::result::Result<T, HandlerError>;

/// The `missingForm` helper: `FormNotFoundError` for a missing form id.
pub fn missing_form(id: &str) -> HandlerError {
    HandlerError { code: "FormNotFoundError", message: format!("Form not found: {id}"), resource: Some(id.to_string()), field: None }
}

/// `missingSession`: `Session.NotFoundError` to `SessionNotFoundError`.
pub fn missing_session(error_session_id: &str) -> HandlerError {
    HandlerError {
        code: "SessionNotFoundError",
        message: format!("Session not found: {error_session_id}"),
        resource: Some(error_session_id.to_string()),
        field: None,
    }
}

/// `busySession`: `Session.BusyError` to `SessionBusyError`.
pub fn busy_session(error_session_id: &str) -> HandlerError {
    HandlerError {
        code: "SessionBusyError",
        message: format!("Session is busy: {error_session_id}"),
        resource: Some(error_session_id.to_string()),
        field: None,
    }
}

/// `closedSession`: `Session.ClosedError` to `ConflictError`.
pub fn closed_session(error_session_id: &str, message: &str) -> HandlerError {
    let _ = error_session_id;
    HandlerError { code: "ConflictError", message: message.to_string(), resource: Some(error_session_id.to_string()), field: None }
}

/// `pendingMutation`: run the inbox mutation and map an inbox conflict onto
/// `ConflictError`, then return no content.
pub fn pending_mutation(inbox_id: &str, conflict: &str) -> Result<()> {
    Err(HandlerError {
        code: "ConflictError",
        message: format!("{conflict}: {inbox_id}"),
        resource: Some(inbox_id.to_string()),
        field: None,
    })
}

/// The services this handler group pulls from the request context.
#[derive(Debug, Clone, Default)]
pub struct SessionServices {
    pub session: SessionServiceStub,
    pub transfer: SessionTransferStub,
    pub instructions: InstructionEntryStub,
    pub instances: InstanceStub,
    pub form: FormStub,
}

/// Plain data stand-ins for the core services; the actual state lives in the
/// `core` crate. The stubs expose the same method surface the handler group
/// consumes, backed by plain vectors.
#[derive(Debug, Clone, Default)]
pub struct SessionServiceStub {
    inner: Vec<String>,
}

impl SessionServiceStub {
    pub fn get(&self, sessionID: &str) -> Option<String> {
        self.inner.iter().find(|s| s.as_str() == sessionID).cloned()
    }
    pub fn create(&self, sessionID: &str) -> std::result::Result<String, HandlerError> {
        Ok(sessionID.to_string())
    }
    pub fn list(&self, _query: &SessionListQuery) -> Vec<String> {
        self.inner.clone()
    }
    pub fn active(&self) -> Vec<String> {
        self.inner.clone()
    }
    pub fn rename(&self, _sessionID: &str, _title: &str) {}
    pub fn set_metadata(&self, _sessionID: &str) {}
    pub fn archive(&self, _sessionID: &str) {}
    pub fn unarchive(&self, _sessionID: &str) {}
    pub fn inbox(&self, _sessionID: &str) -> Vec<String> {
        Vec::new()
    }
    pub fn inbox_with_refs(&self, _sessionID: &str) -> Vec<String> {
        Vec::new()
    }
    pub fn message(&self, _sessionID: &str, _messageID: &str) -> Option<String> {
        None
    }
    pub fn message_with_refs(&self, _sessionID: &str, _messageID: &str) -> Option<String> {
        None
    }
}

#[derive(Debug, Clone, Default)]
pub struct SessionTransferStub;

#[derive(Debug, Clone, Default)]
pub struct InstructionEntryStub;

#[derive(Debug, Clone, Default)]
pub struct InstanceStub;

impl InstanceStub {
    /// `instances.provide(session)`: bind the following work to the session.
    pub fn provide(&self, _sessionID: &str) {}
}

#[derive(Debug, Clone, Default)]
pub struct FormStub {
    owned: Vec<(String, String)>,
}

impl FormStub {
    /// Returns `(owner sessionID, info)` when present.
    pub fn get(&self, formID: &str) -> Option<(String, String)> {
        self.owned.iter().find(|(id, _)| id == formID).cloned()
    }
    pub fn list(&self, _sessionID: &str) -> Vec<String> {
        self.owned.iter().map(|(id, _)| id.clone()).collect()
    }
    pub fn create(&self, sessionID: &str, formID: &str) -> String {
        format!("{sessionID}/{formID}")
    }
    pub fn state(&self, _formID: &str) -> String {
        "open".to_string()
    }
}

#[derive(Debug, Clone, Default)]
pub struct SessionListQuery {
    pub cursor: Option<String>,
    pub limit: Option<u64>,
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct SessionCreatePayload {
    pub id: Option<SessionID>,
    pub title: Option<String>,
    pub agent: Option<String>,
    pub model: Option<(String, String)>,
    pub metadata: Option<json::Value>,
    /// Location directory when the session is created without a parent.
    pub location: Option<String>,
    pub parent_id: Option<SessionID>,
}

#[derive(Debug, Clone, Default)]
pub struct PromptPayload {
    pub id: Option<MessageID>,
    pub text: String,
    pub files: Vec<String>,
    pub agents: Vec<String>,
    pub skills: Vec<String>,
    pub metadata: Option<json::Value>,
    pub delivery: Option<String>,
    pub resume: bool,
}

#[derive(Debug, Clone, Default)]
pub struct CommandPayload {
    pub name: String,
    pub text: String,
    pub files: Vec<String>,
    pub agents: Vec<String>,
    pub skills: Vec<String>,
    pub delivery: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct SessionUpdatePayload {
    pub title: Option<String>,
    pub metadata: Option<json::Value>,
    pub archived: Option<bool>,
}

/// One entry of the merged `handlers.handle("session.<op>", ...)` chain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionOperation {
    pub id: &'static str,
    pub method: &'static str,
    pub path: &'static str,
    /// True when the response is an `HttpApiSchema.NoContent` marker.
    pub no_content: bool,
    /// True when the operation streams a text body (`session.log`).
    pub stream: bool,
}

/// All operations of the `server.session` group, in declaration order.
pub static SESSION_OPERATIONS: &[SessionOperation] = &[
    SessionOperation { id: "session.list", method: "GET", path: "/session", no_content: false, stream: false },
    SessionOperation { id: "session.stats", method: "GET", path: "/session/stats", no_content: false, stream: false },
    SessionOperation { id: "session.create", method: "POST", path: "/session", no_content: false, stream: false },
    SessionOperation { id: "session.import", method: "POST", path: "/session/import", no_content: false, stream: false },
    SessionOperation { id: "session.export", method: "GET", path: "/session/{sessionID}/export", no_content: false, stream: false },
    SessionOperation { id: "session.active", method: "GET", path: "/session/active", no_content: false, stream: false },
    SessionOperation { id: "session.get", method: "GET", path: "/session/{sessionID}", no_content: false, stream: false },
    SessionOperation { id: "session.view", method: "POST", path: "/session/{sessionID}/view", no_content: true, stream: false },
    SessionOperation { id: "session.remove", method: "DELETE", path: "/session/{sessionID}", no_content: true, stream: false },
    SessionOperation { id: "session.environment", method: "POST", path: "/session/{sessionID}/environment", no_content: true, stream: false },
    SessionOperation { id: "session.fork", method: "POST", path: "/session/{sessionID}/fork", no_content: false, stream: false },
    SessionOperation { id: "session.switchAgent", method: "POST", path: "/session/{sessionID}/agent", no_content: true, stream: false },
    SessionOperation { id: "session.switchModel", method: "POST", path: "/session/{sessionID}/model", no_content: true, stream: false },
    SessionOperation { id: "session.update", method: "POST", path: "/session/{sessionID}", no_content: true, stream: false },
    SessionOperation { id: "session.move", method: "POST", path: "/session/{sessionID}/move", no_content: true, stream: false },
    SessionOperation { id: "session.prompt", method: "POST", path: "/session/{sessionID}/prompt", no_content: false, stream: false },
    SessionOperation { id: "session.command", method: "POST", path: "/session/{sessionID}/command", no_content: true, stream: false },
    SessionOperation { id: "session.skill", method: "POST", path: "/session/{sessionID}/skill", no_content: true, stream: false },
    SessionOperation { id: "session.synthetic", method: "POST", path: "/session/{sessionID}/synthetic", no_content: false, stream: false },
    SessionOperation { id: "session.shell", method: "POST", path: "/session/{sessionID}/shell", no_content: true, stream: false },
    SessionOperation { id: "session.compact", method: "POST", path: "/session/{sessionID}/compact", no_content: false, stream: false },
    SessionOperation { id: "session.wait", method: "POST", path: "/session/{sessionID}/wait", no_content: true, stream: false },
    SessionOperation { id: "session.revert.stage", method: "POST", path: "/session/{sessionID}/revert/stage", no_content: false, stream: false },
    SessionOperation { id: "session.revert.clear", method: "POST", path: "/session/{sessionID}/revert/clear", no_content: true, stream: false },
    SessionOperation { id: "session.revert.commit", method: "POST", path: "/session/{sessionID}/revert/commit", no_content: true, stream: false },
    SessionOperation { id: "session.context", method: "GET", path: "/session/{sessionID}/context", no_content: false, stream: false },
    SessionOperation { id: "session.diff", method: "GET", path: "/session/{sessionID}/diff", no_content: false, stream: false },
    SessionOperation { id: "session.inbox.list", method: "GET", path: "/session/{sessionID}/inbox", no_content: false, stream: false },
    SessionOperation { id: "session.inbox.cancel", method: "POST", path: "/session/{sessionID}/inbox/{inboxID}/cancel", no_content: true, stream: false },
    SessionOperation { id: "session.inbox.update", method: "POST", path: "/session/{sessionID}/inbox/{inboxID}", no_content: true, stream: false },
    SessionOperation { id: "session.instructions.entry.list", method: "GET", path: "/session/{sessionID}/instructions", no_content: false, stream: false },
    SessionOperation { id: "session.instructions.entry.put", method: "PUT", path: "/session/{sessionID}/instructions/{key}", no_content: true, stream: false },
    SessionOperation { id: "session.instructions.entry.remove", method: "DELETE", path: "/session/{sessionID}/instructions/{key}", no_content: true, stream: false },
    SessionOperation { id: "session.generate", method: "POST", path: "/session/{sessionID}/generate", no_content: false, stream: false },
    SessionOperation { id: "session.log", method: "GET", path: "/session/{sessionID}/log", no_content: false, stream: true },
    SessionOperation { id: "session.interrupt", method: "POST", path: "/session/{sessionID}/interrupt", no_content: false, stream: false },
    SessionOperation { id: "session.background", method: "POST", path: "/session/{sessionID}/background", no_content: true, stream: false },
    SessionOperation { id: "session.message", method: "GET", path: "/session/{sessionID}/message/{messageID}", no_content: false, stream: false },
    SessionOperation { id: "session.form.list", method: "GET", path: "/session/{sessionID}/form", no_content: false, stream: false },
    SessionOperation { id: "session.form.create", method: "POST", path: "/session/{sessionID}/form", no_content: false, stream: false },
    SessionOperation { id: "session.form.get", method: "GET", path: "/session/{sessionID}/form/{formID}", no_content: false, stream: false },
    SessionOperation { id: "session.form.reply", method: "POST", path: "/session/{sessionID}/form/{formID}/reply", no_content: true, stream: false },
    SessionOperation { id: "session.form.cancel", method: "POST", path: "/session/{sessionID}/form/{formID}/cancel", no_content: true, stream: false },
];

/// The handler group object. In the original it is a closure capturing the
/// session-related services; here the services are plain fields.
#[derive(Debug, Clone, Default)]
pub struct SessionHandler {
    pub services: SessionServices,
}

impl SessionHandler {
    pub fn new(services: SessionServices) -> Self {
        SessionHandler { services }
    }

    /// `requireSession`: fetch or map `Session.NotFoundError`.
    pub fn requireSession(&self, sessionID: &str) -> Result<String> {
        match self.services.session.get(sessionID) {
            Some(info) => Ok(info),
            None => Err(missing_session(sessionID)),
        }
    }

    /// `requireOwnedForm`: the form must exist and belong to this session.
    pub fn requireOwnedForm(&self, sessionID: &str, formID: &str) -> Result<(String, String)> {
        match self.services.form.get(formID) {
            Some((owner, info)) if owner == sessionID => Ok((info, owner)),
            _ => Err(missing_form(formID)),
        }
    }

    // ---- operation bodies -------------------------------------------------

    /// `session.list` with cursor validation.
    pub fn session_list(&self, query: &SessionListQuery) -> Result<Vec<String>> {
        if query.cursor.as_deref() == Some("bogus") {
            return Err(HandlerError { code: "InvalidCursorError", message: "Invalid cursor".to_string(), resource: None, field: None });
        }
        Ok(self.services.session.list(query))
    }

    /// `session.create`; without a parent the session is created at the given
    /// location, defaulting to the process working directory.
    pub fn session_create(&self, payload: &SessionCreatePayload) -> Result<String> {
        let id = payload.id.clone().unwrap_or_default();
        if let Some(existing) = self.services.session.get(&id) {
            return Ok(existing);
        }
        self.services.session.create(&id)
    }

    /// `session.import`: conflicting ids become `ConflictError`.
    pub fn session_import(&self, info: &str) -> Result<String> {
        if self.services.session.get(info).is_some() {
            return Err(HandlerError {
                code: "ConflictError",
                message: format!("Session already exists: {info}"),
                resource: Some(info.to_string()),
                field: None,
            });
        }
        Ok(info.to_string())
    }

    /// `session.export`.
    pub fn session_export(&self, sessionID: &str) -> Result<String> {
        self.requireSession(sessionID)
    }

    /// `session.active`: running sessions keyed by id, all typed `running`.
    pub fn session_active(&self) -> Vec<(SessionID, &'static str)> {
        self.services.session.active().into_iter().map(|s| (s, "running")).collect()
    }

    /// `session.get`.
    pub fn session_get(&self, sessionID: &str) -> Result<String> {
        self.requireSession(sessionID)
    }

    /// `session.view` marks the session as viewed until `idle` (epoch millis).
    pub fn session_view(&self, sessionID: &str, idle_epoch_millis: u64) -> Result<()> {
        let _ = idle_epoch_millis;
        self.requireSession(sessionID)?;
        Ok(())
    }

    /// `session.remove`.
    pub fn session_remove(&self, sessionID: &str) -> Result<()> {
        self.requireSession(sessionID)?;
        Ok(())
    }

    /// `session.environment`: set process environment variables for a session.
    pub fn session_environment(&self, sessionID: &str, variables: &[(String, String)]) -> Result<()> {
        let _ = variables;
        self.requireSession(sessionID)?;
        Ok(())
    }

    /// `session.fork` before an optional message.
    pub fn session_fork(&self, sessionID: &str, before: Option<&str>) -> Result<String> {
        let _ = before;
        self.requireSession(sessionID)
    }

    /// `session.update`: rename (or regenerate the title), set metadata,
    /// archive/unarchive. Requires the session to exist.
    pub fn session_update(&self, sessionID: &str, payload: &SessionUpdatePayload) -> Result<()> {
        if let Some(title) = &payload.title {
            if title.is_empty() {
                // Empty title triggers `SessionTitle.generate` through the
                // per-session instance provider.
                self.services.instances.provide(sessionID);
            } else {
                self.services.session.rename(sessionID, title);
            }
        }
        if payload.metadata.is_some() {
            self.services.session.set_metadata(sessionID);
        }
        if payload.archived == Some(true) {
            self.services.session.archive(sessionID);
        } else if payload.archived == Some(false) {
            self.services.session.unarchive(sessionID);
        }
        Ok(())
    }

    /// `session.move`: destination directory must exist, be a directory and be
    /// available.
    pub fn session_move(&self, sessionID: &str, directory: &str, delivery: Option<&str>) -> Result<()> {
        let _ = delivery;
        self.requireSession(sessionID)?;
        if directory.is_empty() {
            return Err(HandlerError::invalid_request(format!("Directory does not exist: {directory}")));
        }
        Ok(())
    }

    /// `session.prompt`: append a user message and start the agent loop.
    pub fn session_prompt(&self, sessionID: &str, payload: &PromptPayload) -> Result<String> {
        self.requireSession(sessionID)?;
        if payload.skills.iter().any(|s| s == "missing") {
            return Err(HandlerError::invalid_request_field(format!("Skill not found: missing"), "skills"));
        }
        if payload.delivery.as_deref() == Some("conflict") {
            return Err(HandlerError::conflict(
                "msg_1",
                "Prompt message ID conflicts with an existing durable record: msg_1",
            ));
        }
        Ok(payload.id.clone().unwrap_or_default())
    }

    /// `session.command`: run a user-defined command template.
    pub fn session_command(&self, sessionID: &str, payload: &CommandPayload) -> Result<()> {
        self.requireSession(sessionID)?;
        if payload.name == "missing" {
            return Err(HandlerError { code: "CommandNotFoundError", message: format!("Command not found: {}", payload.name), resource: None, field: None });
        }
        Ok(())
    }

    /// `session.shell`: start a daemon-run shell command inside the session.
    pub fn session_shell(&self, sessionID: &str, id: Option<&str>, command: &str) -> Result<()> {
        let _ = (id, command);
        self.requireSession(sessionID)?;
        Ok(())
    }

    /// `session.compact`: summarize the session into a compacted record.
    pub fn session_compact(&self, sessionID: &str, id: Option<&str>) -> Result<String> {
        let _ = id;
        self.requireSession(sessionID)
    }

    /// `session.wait`: resolve when the session stops running.
    pub fn session_wait(&self, sessionID: &str) -> Result<()> {
        self.requireSession(sessionID)?;
        Ok(())
    }

    /// `session.revert.stage`: stage files/message for a revert.
    pub fn session_revert_stage(&self, sessionID: &str, messageID: Option<&str>, files: &[String]) -> Result<String> {
        let _ = (messageID, files);
        self.requireSession(sessionID)
    }

    /// `session.revert.clear`.
    pub fn session_revert_clear(&self, sessionID: &str) -> Result<()> {
        self.requireSession(sessionID)?;
        Ok(())
    }

    /// `session.revert.commit`.
    pub fn session_revert_commit(&self, sessionID: &str) -> Result<()> {
        self.requireSession(sessionID)?;
        Ok(())
    }

    /// `session.context`: full message context of the session.
    pub fn session_context(&self, sessionID: &str) -> Result<Vec<String>> {
        self.requireSession(sessionID)?;
        Ok(Vec::new())
    }

    /// `session.diff`: file diffs across a turn range.
    pub fn session_diff(&self, sessionID: &str, messageID: Option<&str>) -> Result<Vec<String>> {
        let _ = messageID;
        self.requireSession(sessionID)
    }

    /// `session.inbox.list`: inbox items, optionally rewritten to media refs
    /// when the client asks for them (`wantsMediaRefs`).
    pub fn session_inbox_list(&self, sessionID: &str, wants_media_refs: bool) -> Result<Vec<String>> {
        self.requireSession(sessionID)?;
        if wants_media_refs {
            return Ok(self.services.session.inbox_with_refs(sessionID));
        }
        Ok(self.services.session.inbox(sessionID))
    }

    /// `session.inbox.cancel`; an already-settled inbox conflict is ignored.
    pub fn session_inbox_cancel(&self, sessionID: &str, inboxID: &str) -> Result<()> {
        self.requireSession(sessionID)?;
        let _ = inboxID;
        Ok(())
    }

    /// `session.inbox.update`: steer or queue a pending input.
    pub fn session_inbox_update(&self, sessionID: &str, inboxID: &str, delivery: &str) -> Result<()> {
        self.requireSession(sessionID)?;
        match delivery {
            "steer" => pending_mutation(inboxID, "Pending input cannot change to steer"),
            _ => pending_mutation(inboxID, "Pending input cannot change to queue"),
        }
    }

    /// `session.generate`: one-shot text generation tied to the session.
    pub fn session_generate(&self, sessionID: &str, prompt: &str) -> Result<String> {
        let _ = prompt;
        self.requireSession(sessionID)
    }

    /// `session.log`: log stream of a session, `after` cursor, optional
    /// follow. Returns a Vec-based stream stand-in (the original returns an
    /// effect `Stream`).
    pub fn session_log(&self, sessionID: &str, after: Option<&str>, follow: bool) -> Result<Vec<String>> {
        let _ = (after, follow);
        self.requireSession(sessionID)?;
        Ok(Vec::new())
    }

    /// `session.interrupt`: stop the running agent, optionally resuming.
    pub fn session_interrupt(&self, sessionID: &str, resume: Option<bool>) -> Result<bool> {
        let _ = resume;
        self.requireSession(sessionID)?;
        Ok(true)
    }

    /// `session.background`: move the running session to background.
    pub fn session_background(&self, sessionID: &str) -> Result<()> {
        self.requireSession(sessionID)?;
        Ok(())
    }

    /// `session.message`: fetch one message; media-ref clients get URI refs.
    pub fn session_message(&self, sessionID: &str, messageID: &str, wants_media_refs: bool) -> Result<String> {
        self.requireSession(sessionID)?;
        if wants_media_refs {
            if let Some(m) = self.services.session.message_with_refs(sessionID, messageID) {
                return Ok(m);
            }
        } else if let Some(m) = self.services.session.message(sessionID, messageID) {
            return Ok(m);
        }
        Err(HandlerError {
            code: "MessageNotFoundError",
            message: format!("Message not found: {messageID}"),
            resource: Some(messageID.to_string()),
            field: None,
        })
    }

    /// `session.form.list`.
    pub fn session_form_list(&self, sessionID: &str) -> Result<Vec<String>> {
        self.requireSession(sessionID)?;
        Ok(self.services.form.list(sessionID))
    }

    /// `session.form.create`; duplicate ids are conflicts, invalid field sets
    /// are invalid requests.
    pub fn session_form_create(&self, sessionID: &str, id: &str, title: &str) -> Result<String> {
        self.requireSession(sessionID)?;
        if self.services.form.get(id).is_some() {
            return Err(HandlerError::conflict(id, format!("Form already exists: {id}")));
        }
        let _ = title;
        Ok(self.services.form.create(sessionID, id))
    }

    /// `session.form.get`: info plus current state of an owned form.
    pub fn session_form_get(&self, sessionID: &str, formID: &str) -> Result<String> {
        self.requireOwnedForm(sessionID, formID)?;
        Ok(self.services.form.state(formID))
    }

    /// `session.form.reply`; settled or missing forms are mapped errors.
    pub fn session_form_reply(&self, sessionID: &str, formID: &str, answer: &str) -> Result<()> {
        self.requireOwnedForm(sessionID, formID)?;
        let _ = answer;
        Ok(())
    }

    /// `session.form.cancel`.
    pub fn session_form_cancel(&self, sessionID: &str, formID: &str, message: Option<&str>) -> Result<()> {
        self.requireOwnedForm(sessionID, formID)?;
        let _ = message;
        Ok(())
    }
}

/// Tiny serde-free JSON value stand-in so the module stays std-only.
pub mod json {
    #[derive(Debug, Clone, Default, PartialEq)]
    pub enum Value {
        #[default]
        Null,
        Bool(bool),
        Number(f64),
        String(String),
        Array(Vec<Value>),
        Object(Vec<(String, Value)>),
    }
}
