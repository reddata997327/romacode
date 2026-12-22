//! Request/response shapes shared by the engine handlers (Roma:
//! server/dto.rs, re-based onto roma's `json::J`). Handlers take the parsed
//! `J` documents; these helpers validate and render.

use super::RomaError;
use romacode_server::json::{self, J};

/// CreateTaskReq: {name, description?, goal?, run?}
pub fn parse_create_task(req: &J) -> Result<(String, String, String, bool), String> {
    let name = req.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if name.trim().is_empty() {
        return Err("name is required".into());
    }
    let description = req.get("description").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let goal = req.get("goal").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let run = req.get("run").and_then(|v| v.as_bool()).unwrap_or(false);
    Ok((name, description, goal, run))
}

/// ChatReq: {message, conversation_id?}
pub fn parse_chat(req: &J) -> Result<(String, i64), String> {
    let message = req.get("message").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if message.trim().is_empty() {
        return Err("message is required".into());
    }
    let conversation_id = req.get("conversation_id").and_then(|v| v.as_f64()).unwrap_or(0.0) as i64;
    Ok((message, conversation_id))
}

/// ControlReq: {action} — pause | resume | run | stop | timeout | complete
pub fn parse_control(req: &J) -> Result<String, String> {
    let action = req.get("action").and_then(|v| v.as_str()).unwrap_or("").to_string();
    match action.as_str() {
        "pause" | "resume" | "run" | "start" | "stop" | "fail" | "timeout" | "complete" | "done" => Ok(action),
        _ => Err("action must be one of pause|resume|run|stop|timeout|complete".into()),
    }
}

/// GoalsReq: {goals: [...]}
pub fn parse_goals(req: &J) -> Result<Vec<String>, String> {
    let goals: Vec<String> = req
        .get("goals")
        .and_then(|g| g.as_arr())
        .map(|a| a.iter().filter_map(|g| g.as_str().map(String::from)).collect())
        .unwrap_or_default();
    if goals.is_empty() {
        return Err("goals array is required".into());
    }
    Ok(goals)
}

/// FindingReq: {task?, vulnclass, name, severity?, summary?, evidence?}
pub struct FindingReq {
    pub task: i64,
    pub vulnclass: String,
    pub name: String,
    pub severity: String,
    pub summary: String,
    pub evidence: String,
}

pub fn parse_finding(req: &J) -> Result<FindingReq, String> {
    let name = req.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if name.trim().is_empty() {
        return Err("name is required".into());
    }
    Ok(FindingReq {
        task: req.get("task").and_then(|v| v.as_f64()).unwrap_or(0.0) as i64,
        vulnclass: req.get("vulnclass").and_then(|v| v.as_str()).unwrap_or("unknown").to_string(),
        name,
        severity: req.get("severity").and_then(|v| v.as_str()).unwrap_or("info").to_string(),
        summary: req.get("summary").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        evidence: req.get("evidence").and_then(|v| v.as_str()).unwrap_or("").to_string(),
    })
}

/// FindingStatusReq: {status}
pub fn parse_finding_status(req: &J) -> Result<String, String> {
    let status = req.get("status").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if status.is_empty() {
        return Err("status is required".into());
    }
    Ok(status)
}

/// CreateUserReq: {username, display_name?, email?, source?, password?}
/// The password presence only sets `password_set`; the registry store never
/// keeps secrets (the persistent side keeps the hash, crates/db/db/users.rs).
pub struct CreateUserReq {
    pub username: String,
    pub display_name: String,
    pub email: String,
    pub source: String,
    pub has_password: bool,
}

pub fn parse_create_user(req: &J) -> Result<CreateUserReq, String> {
    let username = req.get("username").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if username.trim().is_empty() {
        return Err("username is required".into());
    }
    Ok(CreateUserReq {
        username,
        display_name: req.get("display_name").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        email: req.get("email").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        source: req.get("source").and_then(|v| v.as_str()).unwrap_or("local").to_string(),
        has_password: req
            .get("password")
            .and_then(|v| v.as_str())
            .map(|p| !p.is_empty())
            .unwrap_or(false),
    })
}

/// UpdateUserReq: {display_name?, email?} — the whitelist the handler accepts.
pub fn parse_update_user(req: &J) -> Result<(String, String), String> {
    Ok((
        req.get("display_name").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        req.get("email").and_then(|v| v.as_str()).unwrap_or("").to_string(),
    ))
}

/// writeErr mirror: an error document for a handler result.
pub fn err_doc(status: u16, msg: &str) -> J {
    json::o(vec![
        ("_status", json::n(status as f64)),
        ("error", json::s(msg)),
    ])
}

/// internal(e): a 500 error document.
pub fn internal(e: RomaError) -> J {
    err_doc(500, &e.0)
}

/// okJson helper.
pub fn ok_doc(v: J) -> J {
    v
}
