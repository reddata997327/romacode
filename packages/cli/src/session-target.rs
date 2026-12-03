//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/session-target.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import type { LocationGetOutput, ModelRef, RomacodeClient, SessionInfo } from "@romacode/client/promise"
//!   import { Model } from "@romacode/schema/model"
//!   import path from "node:path"
//!   import { errorMessage } from "./util/error"
//!
//! The Romacode SDK client is runtime-bound, so the port expresses the server
//! surface as the `SessionClient` trait and keeps every piece of control
//! flow — session selection, forking, paging for the latest session, and the
//! worktree location math — as real Rust logic.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const SESSION_PAGE_LIMIT: i64 = 50;

/// `ModelRef`: `providerID` / `id` / optional `variant`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelRef {
    pub provider_id: String,
    pub id: String,
    pub variant: Option<String>,
}

/// `SessionInfo` subset the CLI consumes.
#[derive(Debug, Clone, Default)]
pub struct SessionInfo {
    pub id: String,
    pub title: Option<String>,
    pub project_id: String,
    pub directory: String,
    pub agent: Option<String>,
    pub model: Option<ModelRef>,
    pub time_created: i64,
    pub time_updated: i64,
}

/// `LocationGetOutput`.
#[derive(Debug, Clone, Default)]
pub struct LocationOutput {
    pub directory: String,
    pub project_id: String,
    pub project_directory: String,
}

/// `SessionTarget`.
#[derive(Debug, Clone, Default)]
pub struct SessionTarget {
    pub session: SessionInfo,
    pub location: LocationOutput,
    pub model: Option<ModelRef>,
    pub agent: Option<String>,
    pub resume: bool,
}

/// Errors surfaced by target resolution.
#[derive(Debug, Clone)]
pub enum SessionTargetError {
    /// Thrown when `--session` names a missing session (the mini runner
    /// matches on the exact message "Session not found").
    SessionNotFound,
    /// Mutating the server failed (`SessionTargetMutationError`).
    Mutation(String),
    /// Any other failure.
    Other(String),
}

impl SessionTargetError {
    pub fn message(&self) -> String {
        match self {
            SessionTargetError::SessionNotFound => "Session not found".to_string(),
            SessionTargetError::Mutation(m) => m.clone(),
            SessionTargetError::Other(m) => m.clone(),
        }
    }
}

/// The server calls `resolveSessionTarget` needs, standing in for
/// `RomacodeClient` (async HTTP in the original).
pub trait SessionClient {
    /// `client.session.get({ sessionID })`; `Ok(None)` for a missing session.
    fn session_get(&self, session_id: &str) -> Result<Option<SessionInfo>, SessionTargetError>;
    /// `client.session.fork({ sessionID })`.
    fn session_fork(&self, session_id: &str) -> Result<SessionInfo, SessionTargetError>;
    /// `client.session.create(...)`.
    fn session_create(
        &self,
        id: Option<&str>,
        agent: Option<&str>,
        model: Option<&ModelRef>,
        directory: &str,
    ) -> Result<SessionInfo, SessionTargetError>;
    /// `client.session.environment({ sessionID, variables })`.
    fn session_environment(
        &self,
        session_id: &str,
        variables: &std::collections::HashMap<String, String>,
    ) -> Result<(), SessionTargetError>;
    /// `client.session.list(...)` with cursor paging inputs.
    fn session_list(
        &self,
        directory: &str,
        limit: i64,
        cursor: Option<&str>,
    ) -> Result<(Vec<SessionInfo>, Option<String>), SessionTargetError>;
    /// `client.location.get(...)`.
    fn location_get(&self, directory: Option<&str>) -> Result<LocationOutput, SessionTargetError>;
    /// `client.worktree.create(...)`.
    fn worktree_create(&self, project_id: &str, from: &str, name: Option<&str>) -> Result<String, SessionTargetError>;
}

/// `SessionTargetPreparation`: adjusts the model/agent pair before creation.
pub type Preparation<'a> = dyn Fn(&LocationOutput, Option<&SessionInfo>, Option<ModelRef>, Option<String>) -> (Option<ModelRef>, Option<String>) + 'a;

/// `resolveSessionTarget`.
pub fn resolve_session_target(
    client: &dyn SessionClient,
    location: Option<&str>,
    r#continue: bool,
    session: Option<&str>,
    fork: bool,
    model: Option<ModelRef>,
    agent: Option<String>,
    environment: Option<&std::collections::HashMap<String, String>>,
    prepare: &Preparation<'_>,
) -> Result<SessionTarget, SessionTargetError> {
    let selection = select_session(client, location, r#continue, session, fork)?;
    let selected = selection.session.clone();
    let location = match selection.location {
        Some(location) => location,
        None => resolve_location(client, selected.as_ref().map(|s| s.directory.as_str()).or(location))?,
    };
    let (prepared_model, prepared_agent) = prepare(
        &location,
        selected.as_ref(),
        model.or_else(|| selected.as_ref().and_then(|s| s.model.clone())),
        agent.or_else(|| selected.as_ref().and_then(|s| s.agent.clone())),
    );
    let created = match selected {
        Some(session) => session,
        None => client
            .session_create(session, prepared_agent.as_deref(), prepared_model.as_ref(), &location.directory)
            .map_err(|e| match e {
                SessionTargetError::Other(m) => SessionTargetError::Mutation(m),
                other => other,
            })?,
    };
    if let Some(environment) = environment {
        client
            .session_environment(&created.id, environment)
            .map_err(|e| match e {
                SessionTargetError::Other(m) => SessionTargetError::Mutation(m),
                other => other,
            })?;
    }
    Ok(SessionTarget {
        resume: selection.session.is_some(),
        session: created.clone(),
        location,
        model: prepared_model,
        agent: prepared_agent.or(created.agent),
    })
}

/// `parseSessionTargetModel`: `provider/model` with an optional
/// `#variant` suffix. `None` when the shape does not match.
pub fn parse_session_target_model(value: &str) -> Option<ModelRef> {
    if value.is_empty() {
        return None;
    }
    let (base, variant) = match value.split_once('#') {
        Some((base, variant)) => (base, Some(variant.to_string())),
        None => (value, None),
    };
    let (provider_id, id) = base.split_once('/')?;
    if provider_id.is_empty() || id.is_empty() {
        return None;
    }
    Some(ModelRef { provider_id: provider_id.to_string(), id: id.to_string(), variant })
}

struct Selection {
    session: Option<SessionInfo>,
    location: Option<LocationOutput>,
}

/// `selectSession`.
fn select_session(
    client: &dyn SessionClient,
    location: Option<&str>,
    r#continue: bool,
    session: Option<&str>,
    fork: bool,
) -> Result<Selection, SessionTargetError> {
    let explicit = match session {
        Some(session) => client.session_get(session)?,
        None => None,
    };
    if session.is_some() && explicit.is_none() {
        if fork {
            return Err(SessionTargetError::SessionNotFound);
        }
        return Ok(Selection { session: None, location: None });
    }
    if let Some(explicit) = explicit {
        let session = if fork { fork_session(client, &explicit.id)? } else { explicit };
        return Ok(Selection { session: Some(session), location: None });
    }
    if !r#continue {
        return Ok(Selection { session: None, location: None });
    }
    let location = resolve_location(client, location)?;
    let selected = latest_session(client, &location, None)?;
    Ok(Selection {
        session: match selected {
            Some(selected) => Some(if fork { fork_session(client, &selected.id)? } else { selected }),
            None => None,
        },
        location: Some(location),
    })
}

fn fork_session(client: &dyn SessionClient, session_id: &str) -> Result<SessionInfo, SessionTargetError> {
    client.session_fork(session_id).map_err(|e| match e {
        SessionTargetError::Other(m) => SessionTargetError::Mutation(m),
        other => other,
    })
}

/// `resolveLocation`.
fn resolve_location(client: &dyn SessionClient, directory: Option<&str>) -> Result<LocationOutput, SessionTargetError> {
    client.location_get(directory)
}

/// `latestSession`: walk `desc`-ordered pages until a session matches the
/// location's directory exactly.
fn latest_session(
    client: &dyn SessionClient,
    location: &LocationOutput,
    cursor: Option<&str>,
) -> Result<Option<SessionInfo>, SessionTargetError> {
    let (data, next_cursor) = client.session_list(&location.directory, SESSION_PAGE_LIMIT, cursor)?;
    if let Some(selected) = data.iter().find(|s| s.directory == location.directory) {
        return Ok(Some(selected.clone()));
    }
    match next_cursor {
        Some(next) if !data.is_empty() => latest_session(client, location, Some(&next)),
        _ => Ok(None),
    }
}

/// `findSession`: `Ok(None)` for a missing session, other errors propagate.
pub fn find_session(client: &dyn SessionClient, session_id: &str) -> Result<Option<SessionInfo>, SessionTargetError> {
    client.session_get(session_id)
}

/// `createWorktreeLocation`: create a new worktree of the location's project,
/// keeping the caller's subfolder when the worktree has it.
pub fn create_worktree_location(
    client: &dyn SessionClient,
    location: Option<&str>,
    name: Option<&str>,
) -> Result<(String, String), SessionTargetError> {
    let base = resolve_location(client, location)?;
    let created = client
        .worktree_create(&base.project_id, &base.project_directory, name)
        .map_err(|e| match e {
            SessionTargetError::Other(m) => SessionTargetError::Mutation(m),
            other => other,
        })?;
    let subfolder = path_relative(&base.project_directory, &base.directory);
    if subfolder.is_empty() || subfolder.starts_with("..") || path_is_absolute(&subfolder) {
        return Ok((created.clone(), created));
    }
    let directory = path_join(&created, &subfolder);
    match resolve_location(client, Some(&directory)) {
        Ok(_) => Ok((created.clone(), directory)),
        Err(_) => Ok((created.clone(), created)),
    }
}

// --- node:path helpers used above -------------------------------------------

/// `path.relative(from, to)` for the common same-root cases.
pub fn path_relative(from: &str, to: &str) -> String {
    let from_norm = from.trim_end_matches(['/', '\\']);
    let to_norm = to.trim_end_matches(['/', '\\']);
    if to_norm == from_norm {
        return String::new();
    }
    if let Some(rest) = to_norm.strip_prefix(from_norm) {
        let rest = rest.trim_start_matches(['/', '\\']);
        return rest.to_string();
    }
    // Different roots: the original fell through to a ../ walk; callers in
    // this module only test for emptiness/.., so the destination stands in.
    to_norm.to_string()
}

/// `path.isAbsolute`
pub fn path_is_absolute(path: &str) -> bool {
    if path.starts_with('/') || path.starts_with('\\') {
        return true;
    }
    // Windows drive letters, e.g. `C:\`
    let bytes = path.as_bytes();
    bytes.len() >= 3 && bytes[1] == b':' && (bytes[2] == b'\\' || bytes[2] == b'/')
}

/// `path.join` with separator normalization for the platform.
pub fn path_join(base: &str, rest: &str) -> String {
    let sep = if cfg!(windows) { '\\' } else { '/' };
    let base = base.trim_end_matches(['/', '\\']);
    format!("{base}{sep}{rest}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_ref_parsing() {
        assert_eq!(
            parse_session_target_model("anthropic/claude"),
            Some(ModelRef { provider_id: "anthropic".into(), id: "claude".into(), variant: None })
        );
        assert_eq!(
            parse_session_target_model("openai/gpt#fast"),
            Some(ModelRef { provider_id: "openai".into(), id: "gpt".into(), variant: Some("fast".into()) })
        );
        assert_eq!(parse_session_target_model("nomodel"), None);
        assert_eq!(parse_session_target_model("/id"), None);
        assert_eq!(parse_session_target_model("p/"), None);
    }

    #[test]
    fn relative_path_rules() {
        assert_eq!(path_relative("/repo", "/repo/sub/dir"), "sub/dir");
        assert_eq!(path_relative("/repo", "/repo"), "");
        assert_eq!(path_relative("/repo", "/other"), "/other");
    }
}
