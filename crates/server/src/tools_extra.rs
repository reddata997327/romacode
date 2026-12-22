// The extended agent tool set, ported from ocd's tool catalog (`oc-tools/src/tools/`):
// `subagent`, `question`, `patch`, `mcp_resource`, `image_generate`, `video_generate`,
// `machine`, `classify` and `opencode`. Same std-only, synchronous executor shape as
// `tools.rs` — every tool runs real logic against the local filesystem, the session
// store, the MCP manager or HTTP backends (HTTPS through curl via `fetch::request`).
//
// Subagent semantics mirror ocd's `subagent` tool: a child session with a fresh
// context is created under the current session, the prompt is enqueued, and the
// agent loop runs in the background; the call returns immediately with the
// sessionID. Follow-up prompts resume the same child by passing `sessionID`.
#![allow(dead_code)]

use crate::json::{self, J};
use crate::mcp::ToolCx;
use crate::tools::Call;
use std::sync::Arc;

// ---- arg helpers (same shape as tools.rs) ----------------------------------

pub(crate) fn arg_str(call: &Call, key: &str) -> Option<String> {
    call.input
        .get(key)
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .or_else(|| {
            call.input.get(key).and_then(|v| match v {
                J::Num(n) => Some(n.to_string()),
                J::Bool(b) => Some(b.to_string()),
                _ => None,
            })
        })
}

fn arg_num(call: &Call, key: &str) -> Option<f64> {
    call.input
        .get(key)
        .and_then(|v| v.as_f64())
        .or_else(|| arg_str(call, key)?.parse().ok())
}

// ==================================================================================== subagent

/// The subagent nesting limit: `experimental.subagent_depth` in the merged config,
/// 1 (no nested subagents) when unset — the same default ocd ships.
pub const SUBAGENT_DEFAULT_DEPTH: f64 = 1.0;

fn subagent_depth(state: &Arc<crate::AppState>) -> f64 {
    let data = state.store.data.lock().unwrap();
    data.config
        .get("experimental")
        .and_then(|e| e.get("subagent_depth"))
        .and_then(|v| v.as_f64())
        .filter(|d| *d >= 1.0 && *d <= 5.0)
        .unwrap_or(SUBAGENT_DEFAULT_DEPTH)
}

/// How many ancestors the session has (0 = a primary session).
fn parent_chain_len(state: &Arc<crate::AppState>, session_id: &str) -> u64 {
    let data = state.store.data.lock().unwrap();
    let mut current = Some(session_id.to_string());
    let mut depth = 0u64;
    let mut guard = 0;
    while let Some(id) = current {
        guard += 1;
        if guard > 16 {
            break;
        }
        current = data
            .sessions
            .iter()
            .find(|s| s.get("id").and_then(|v| v.as_str()) == Some(id.as_str()))
            .and_then(|s| s.get("parentID"))
            .and_then(|v| v.as_str())
            .map(String::from);
        if current.is_some() {
            depth += 1;
        }
    }
    depth
}

fn find_session<'a>(data: &'a crate::store::Data, id: &str) -> Option<&'a J> {
    data.sessions
        .iter()
        .find(|s| s.get("id").and_then(|v| v.as_str()) == Some(id))
}

/// Create the child session document (the same shape `session.create` writes).
fn create_child_session(state: &Arc<crate::AppState>, parent: &str, title: &str) -> String {
    let id = json::id("ses");
    let now = json::now_ms();
    let directory = {
        let data = state.store.data.lock().unwrap();
        find_session(&data, parent)
            .and_then(|s| s.get("directory"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    };
    let doc = json::o(vec![
        ("id", json::s(&id)),
        ("title", json::s(title)),
        ("parentID", json::s(parent)),
        ("directory", json::s(&directory)),
        ("time", json::o(vec![("created", json::n(now)), ("updated", json::n(now))])),
        ("metadata", json::o(vec![])),
        ("archived", json::b(false)),
        ("revert", J::Null),
    ]);
    {
        let mut data = state.store.data.lock().unwrap();
        data.sessions.push(doc.clone());
    }
    state.store.save();
    state.publish(
        "session.created",
        json::o(vec![
            ("sessionID", json::s(&id)),
            ("projectID", json::s(&directory)),
            ("location", json::o(vec![("directory", json::s(&directory))])),
            ("slug", json::s("session")),
            ("title", json::s(title)),
            ("parentID", json::s(parent)),
            ("version", json::s(crate::VERSION)),
        ]),
    );
    id
}

/// `subagent` — spawn (or resume) a background child session and enqueue the prompt.
pub fn tool_subagent(cx: &ToolCx, call: &Call) -> Result<String, String> {
    let agent = arg_str(call, "agent")
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "general".to_string());
    let description = arg_str(call, "description").unwrap_or_default();
    let prompt = arg_str(call, "prompt").filter(|s| !s.trim().is_empty()).ok_or("subagent needs a non-empty `prompt`")?;
    let resume = arg_str(call, "sessionID").filter(|s| !s.trim().is_empty());
    let state = cx.state.clone();
    let parent = cx.session_id;

    // the agent must exist and must be a subagent-mode agent
    if !crate::handlers_mods::agent::agent_exists(&agent) {
        let names: Vec<String> = crate::handlers_mods::agent::agent_list(&state)
            .iter()
            .filter_map(|a| a.get("id").and_then(|v| v.as_str()).map(String::from))
            .collect();
        return Err(format!("Unknown agent: {agent}; available: {}", names.join(", ")));
    }
    let mode = crate::handlers_mods::agent::agent_list(&state)
        .iter()
        .find(|a| a.get("id").and_then(|v| v.as_str()) == Some(agent.as_str()))
        .and_then(|a| a.get("mode").and_then(|v| v.as_str()).map(String::from))
        .unwrap_or_default();
    if mode == "primary" {
        return Err(format!("Agent {agent} cannot run as a subagent (mode=primary)"));
    }

    // nesting limit
    let depth = parent_chain_len(&state, parent);
    let limit = subagent_depth(&state);
    if depth as f64 >= limit {
        return Err(format!(
            "Subagent depth limit reached ({}). Raise \"experimental.subagent_depth\" in the config to allow nested subagents.",
            limit as i64
        ));
    }

    // resolve or create the child session
    let (child_id, first_run) = match &resume {
        Some(id) => {
            let ok = {
                let data = state.store.data.lock().unwrap();
                find_session(&data, id).is_some_and(|s| s.get("parentID").and_then(|v| v.as_str()) == Some(parent))
            };
            if !ok {
                return Err(format!("Session {id} is not a child of the current session"));
            }
            (id.clone(), false)
        }
        None => {
            if description.trim().is_empty() {
                return Err("subagent needs a `description` for a new child session".into());
            }
            let id = create_child_session(&state, parent, &description);
            (id, true)
        }
    };

    if first_run {
        // enqueue the prompt as a user message in the child (the same wire shape
        // `session.prompt` writes) and start its agent loop.
        let msg_id = json::id("msg");
        let text = format!("You are a subagent spawned by another session. Work the task fully, then summarise.\n\nTask: {prompt}");
        let msg = json::o(vec![
            ("id", json::s(&msg_id)),
            ("type", json::s("user")),
            ("time_created", json::n(json::now_ms())),
            ("files", json::a(vec![])),
            ("metadata", json::o(vec![("subagentOf", json::s(parent)), ("agent", json::s(&agent))])),
            ("parts", json::a(vec![json::o(vec![("type", json::s("text")), ("text", json::s(&text))])])),
        ]);
        {
            let mut data = state.store.data.lock().unwrap();
            data.messages
                .entry(child_id.clone())
                .or_default()
                .push(msg.clone());
            let mut inbox_item = msg.clone();
            inbox_item.set("text", json::s(&text));
            inbox_item.set("delivery", json::s("steer"));
            let entry = data.inbox.entry(child_id.clone()).or_default();
            entry.retain(|i| i.get("id").and_then(|v| v.as_str()) != Some(&msg_id));
            entry.push(inbox_item);
        }
        state.store.save();
        state.publish(
            "message.updated",
            json::o(vec![("sessionID", json::s(&child_id)), ("message", msg)]),
        );
        crate::publish_inbox_enqueued(&state, &child_id, &msg_id, "steer");
    } else {
        // follow-up on a finished child: a queued prompt the next loop picks up
        let msg_id = json::id("msg");
        let msg = json::o(vec![
            ("id", json::s(&msg_id)),
            ("type", json::s("user")),
            ("time_created", json::n(json::now_ms())),
            ("files", json::a(vec![])),
            ("metadata", J::Null),
            ("parts", json::a(vec![json::o(vec![("type", json::s("text")), ("text", json::s(&prompt))])])),
        ]);
        {
            let mut data = state.store.data.lock().unwrap();
            data.messages
                .entry(child_id.clone())
                .or_default()
                .push(msg.clone());
            let mut inbox_item = msg.clone();
            inbox_item.set("text", json::s(&prompt));
            inbox_item.set("delivery", json::s("queue"));
            let entry = data.inbox.entry(child_id.clone()).or_default();
            entry.push(inbox_item);
        }
        state.store.save();
        crate::publish_inbox_enqueued(&state, &child_id, &msg_id, "queue");
    }
    crate::run_agent_loop(&state, &child_id);

    Ok([
        format!("The subagent is working in the background (sessionID: {child_id}). You will receive a <background-result kind=\"subagent\"> message when it goes idle."),
        "DO NOT sleep, poll, proactively check on its progress, or duplicate this subagent's work.".to_string(),
        "Work on non-overlapping tasks, or briefly tell the user what you launched and end your response.".to_string(),
        format!("To send it follow-ups, call subagent again with sessionID: {child_id}."),
    ]
    .join("\n"))
}

// ==================================================================================== question

/// `question` — ask the user structured questions through a session form and wait
/// for the answer. The form is visible to every client over the API
/// (GET/POST `/api/session/{id}/form`), so web UIs can answer it; the TUI answers
/// through the same endpoint. The wait is bounded (`timeout` seconds, default 120,
/// maximum 600).
pub fn tool_question(cx: &ToolCx, call: &Call) -> Result<String, String> {
    let questions = call
        .input
        .get("questions")
        .and_then(|v| v.as_arr())
        .map(|a| a.to_vec())
        .ok_or("question needs a `questions` array")?;
    if questions.is_empty() || questions.len() > 8 {
        return Err("questions must hold 1-8 entries".into());
    }
    let timeout = arg_num(call, "timeout")
        .unwrap_or(120.0)
        .clamp(1.0, 600.0) as u64;

    // build the form fields (q0..qn), mirroring ocd's `to_field`
    let mut fields: Vec<J> = Vec::new();
    let mut labels: Vec<String> = Vec::new();
    for (i, q) in questions.iter().enumerate() {
        let question = q.get("question").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
        let header = q.get("header").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
        let multiple = q.get("multiple").and_then(|v| v.as_bool()).unwrap_or(false);
        if question.is_empty() {
            return Err(format!("questions[{i}].question is required"));
        }
        let options = q
            .get("options")
            .and_then(|v| v.as_arr())
            .map(|a| {
                a.iter()
                    .filter_map(|o| {
                        let label = o.get("label").and_then(|v| v.as_str())?;
                        Some(json::o(vec![
                            ("value", json::s(label)),
                            ("label", json::s(label)),
                            ("description", o.get("description").cloned().unwrap_or(J::Null)),
                        ]))
                    })
                    .collect::<Vec<J>>()
            })
            .unwrap_or_default();
        labels.push(question.clone());
        fields.push(json::o(vec![
            ("key", json::s(format!("q{i}"))),
            ("title", json::s(if header.is_empty() { question.clone() } else { header })),
            ("description", json::s(question.clone())),
            ("type", json::s(if multiple { "multiselect" } else { "string" })),
            ("options", J::Arr(options)),
            ("custom", json::b(true)),
        ]));
    }

    // create the form (the same store shape `form.create` writes) + publish
    let form_id = format!("form_{}", json::id("q").trim_start_matches("q_"));
    let state = cx.state.clone();
    let sid = cx.session_id.to_string();
    let doc = json::o(vec![
        ("id", json::s(&form_id)),
        ("sessionID", json::s(&sid)),
        ("title", json::s("Questions")),
        ("fields", J::Arr(fields)),
        ("state", json::s("pending")),
        ("time_created", json::n(json::now_ms())),
    ]);
    {
        let mut data = state.store.data.lock().unwrap();
        data.forms.entry(sid.clone()).or_default().push(doc.clone());
    }
    state.store.save();
    state.publish_located(
        "form.created",
        json::o(vec![("form", doc.clone())]),
        cx.directory,
    );

    // bounded wait for the reply (form.reply sets state=replied/cancelled)
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(timeout);
    loop {
        std::thread::sleep(std::time::Duration::from_millis(250));
        let state_now = {
            let data = state.store.data.lock().unwrap();
            data.forms
                .get(&sid)
                .and_then(|fs| fs.iter().find(|f| f.get("id").and_then(|v| v.as_str()) == Some(&form_id)))
                .and_then(|f| f.get("state").and_then(|v| v.as_str()).map(String::from))
        };
        match state_now.as_deref() {
            Some("replied") | Some("cancelled") => break,
            _ => {}
        }
        if std::time::Instant::now() >= deadline {
            break;
        }
    }
    // read the answer (if any)
    let (final_state, answer) = {
        let data = state.store.data.lock().unwrap();
        data.forms
            .get(&sid)
            .and_then(|fs| fs.iter().find(|f| f.get("id").and_then(|v| v.as_str()) == Some(&form_id)))
            .map(|f| {
                (
                    f.get("state").and_then(|v| v.as_str()).unwrap_or("pending").to_string(),
                    f.get("answer").cloned(),
                )
            })
            .unwrap_or(("pending".to_string(), None))
    };

    // format the answers as the model content (ocd's `to_model_content` shape)
    let mut parts: Vec<String> = Vec::new();
    for (i, q) in labels.iter().enumerate() {
        let answered = answer
            .as_ref()
            .and_then(|a| a.get(&format!("q{i}")))
            .map(|v| match v {
                J::Arr(items) => items
                    .iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect::<Vec<_>>()
                    .join(", "),
                J::Str(s) => s.clone(),
                J::Bool(b) => b.to_string(),
                J::Num(n) => n.to_string(),
                _ => String::new(),
            })
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Unanswered".into());
        parts.push(format!("\"{q}\"=\"{answered}\""));
    }
    let content = format!("User has answered your questions: {}. You can now continue with the user's answers in mind.", parts.join(", "));
    match final_state.as_str() {
        "replied" => Ok(content),
        "cancelled" => Err("The user dismissed the questions (form cancelled)".into()),
        _ => Ok(format!(
            "No answer within {timeout}s. The form {form_id} is still pending on this session — the user can answer it via POST /api/session/{sid}/form/{form_id}; ask again later or continue with your best judgement."
        )),
    }
}

// ==================================================================================== patch

/// `patch` — apply a multi-file edit in the `*** Begin Patch` format
/// (`*** Add File:`, `*** Delete File:`, `*** Update File:` with optional
/// `*** Move to:` and `@@` hunks of ` ` / `-` / `+` lines). Real filesystem edits.
pub fn tool_patch(cx: &ToolCx, call: &Call) -> Result<String, String> {
    let patch = arg_str(call, "patch")
        .or_else(|| arg_str(call, "input"))
        .filter(|s| !s.trim().is_empty())
        .ok_or("patch needs the `patch` text")?;
    let root = cx.directory;
    let (added, updated, deleted) = apply_patch(root, &patch)?;
    let mut out = String::new();
    if !added.is_empty() {
        out.push_str(&format!("Added: {}\n", added.join(", ")));
    }
    if !updated.is_empty() {
        out.push_str(&format!("Updated: {}\n", updated.join(", ")));
    }
    if !deleted.is_empty() {
        out.push_str(&format!("Deleted: {}\n", deleted.join(", ")));
    }
    if out.is_empty() {
        out.push_str("The patch contained no file operations.\n");
    }
    Ok(out)
}

fn resolve_in(root: &str, rel: &str) -> Result<std::path::PathBuf, String> {
    let rel = rel.trim();
    if rel.is_empty() {
        return Err("empty file path in patch".into());
    }
    if rel.starts_with('/') || rel.contains("..") {
        return Err(format!("path escapes the project directory: {rel}"));
    }
    Ok(std::path::Path::new(root).join(rel))
}

/// Parse and apply a `*** Begin Patch` document. Returns (added, updated, deleted).
pub fn apply_patch(root: &str, patch: &str) -> Result<(Vec<String>, Vec<String>, Vec<String>), String> {
    let text = patch.trim();
    let body = text
        .strip_prefix("*** Begin Patch")
        .ok_or("patch must start with `*** Begin Patch`")?
        .trim_start();
    let body = body
        .strip_suffix("*** End Patch")
        .unwrap_or(body)
        .trim();
    if body.is_empty() {
        return Err("empty patch body".into());
    }

    let mut added = Vec::new();
    let mut updated = Vec::new();
    let mut deleted = Vec::new();

    // split into operations by `*** ` section headers
    let mut lines = body.lines().peekable();
    while let Some(line) = lines.next() {
        let line = line.trim_end();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix("*** Add File: ") {
            let path = rest.trim();
            let mut content = String::new();
            while let Some(l) = lines.peek() {
                if l.starts_with("*** ") || l.starts_with("@@ ") {
                    break;
                }
                let l = lines.next().unwrap();
                let Some(body_line) = l.strip_prefix('+') else {
                    return Err(format!("Add File {path}: every content line must start with '+'"));
                };
                content.push_str(body_line);
                content.push('\n');
            }
            let path_buf = resolve_in(root, path)?;
            if let Some(parent) = path_buf.parent() {
                std::fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
            }
            std::fs::write(&path_buf, &content).map_err(|e| format!("write {}: {e}", path_buf.display()))?;
            added.push(path.to_string());
        } else if let Some(rest) = line.strip_prefix("*** Delete File: ") {
            let path = rest.trim();
            let path_buf = resolve_in(root, path)?;
            if !path_buf.exists() {
                return Err(format!("Delete File {path}: file does not exist"));
            }
            std::fs::remove_file(&path_buf).map_err(|e| format!("delete {}: {e}", path_buf.display()))?;
            deleted.push(path.to_string());
        } else if let Some(rest) = line.strip_prefix("*** Update File: ") {
            let path = rest.trim();
            let mut move_to: Option<String> = None;
            // optional `*** Move to:` line
            while let Some(l) = lines.peek() {
                if let Some(m) = l.strip_prefix("*** Move to: ") {
                    move_to = Some(m.trim().to_string());
                    lines.next();
                } else {
                    break;
                }
            }
            // collect hunks until the next `*** ` header
            let mut hunks: Vec<Vec<(char, String)>> = Vec::new();
            let mut current: Option<Vec<(char, String)>> = None;
            while let Some(l) = lines.peek() {
                if l.starts_with("*** ") {
                    break;
                }
                let l = lines.next().unwrap().trim_end();
                if l.starts_with("@@") {
                    if let Some(c) = current.take() {
                        if !c.is_empty() {
                            hunks.push(c);
                        }
                    }
                    current = Some(Vec::new());
                    continue;
                }
                if l.is_empty() {
                    // blank line = context line with empty content
                    if let Some(c) = current.as_mut() {
                        c.push((' ', String::new()));
                    }
                    continue;
                }
                let (kind, body_line) = match (l.chars().next(), l.get(1..)) {
                    (Some('+'), Some(b)) => ('+', b.to_string()),
                    (Some('-'), Some(b)) => ('-', b.to_string()),
                    (Some(' '), Some(b)) => (' ', b.to_string()),
                    _ => return Err(format!("Update File {path}: line {l:?} must start with ' ', '-' or '+'")),
                };
                if current.is_none() {
                    current = Some(Vec::new());
                }
                current.as_mut().unwrap().push((kind, body_line));
            }
            if let Some(c) = current.take() {
                if !c.is_empty() {
                    hunks.push(c);
                }
            }
            let path_buf = resolve_in(root, path)?;
            let original = std::fs::read_to_string(&path_buf)
                .map_err(|e| format!("Update File {path}: {e}"))?;
            let mut content = original.clone();
            let mut changes = 0usize;
            for hunk in &hunks {
                content = apply_hunk(&content, hunk, path)?;
                changes += 1;
            }
            let dest_buf = match &move_to {
                Some(dest) => {
                    let dest = resolve_in(root, dest)?;
                    if let Some(parent) = dest.parent() {
                        std::fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
                    }
                    dest
                }
                None => path_buf.clone(),
            };
            std::fs::write(&dest_buf, &content).map_err(|e| format!("write {}: {e}", dest_buf.display()))?;
            if move_to.is_some() {
                std::fs::remove_file(&path_buf).map_err(|e| format!("move away {}: {e}", path_buf.display()))?;
            }
            updated.push(if let Some(dest) = &move_to {
                format!("{path} -> {dest}")
            } else {
                path.to_string()
            });
            let _ = changes;
        } else if line.starts_with("*** End Patch") {
            break;
        } else {
            return Err(format!("unrecognized patch line: {line:?}"));
        }
    }
    Ok((added, updated, deleted))
}

/// Apply one hunk to `content`: locate the context+removed run, splice the
/// additions in. The first hunk line group (context and '-' lines) must match
/// exactly once.
fn apply_hunk(content: &str, hunk: &[(char, String)], path: &str) -> Result<String, String> {
    // The "old" text the hunk anchors on is the hunk's ' ' (context) and '-' (removed)
    // lines in their original interleaved order; '+' lines are insertions.
    let pre: Vec<&str> = hunk
        .iter()
        .filter(|(kind, _)| *kind == ' ' || *kind == '-')
        .map(|(_, line)| line.as_str())
        .collect();
    let added: Vec<String> = hunk
        .iter()
        .filter(|(kind, _)| *kind == '+')
        .map(|(_, line)| line.clone())
        .collect();
    if pre.is_empty() {
        // pure insertion with no anchor: append at the end
        let mut out = content.to_string();
        for a in &added {
            out.push_str(a);
            out.push('\n');
        }
        return Ok(out);
    }
    // find the run of consecutive lines equal to `pre`
    let lines: Vec<&str> = content.lines().collect();
    let mut at: Option<usize> = None;
    let mut matches = 0usize;
    if lines.len() >= pre.len() {
        for start in 0..=(lines.len() - pre.len()) {
            if lines[start..start + pre.len()] == pre[..] {
                matches += 1;
                if at.is_none() {
                    at = Some(start);
                }
            }
        }
    }
    if matches != 1 {
        return Err(format!(
            "Update File {path}: hunk context matches {matches} times (must be exactly once); add surrounding context lines"
        ));
    }
    let start = at.unwrap();
    // the replacement is the hunk walked in order: context kept, removals dropped,
    // additions inserted where they appear
    let replacement: Vec<&str> = hunk
        .iter()
        .filter(|(kind, _)| *kind == ' ' || *kind == '+')
        .map(|(_, line)| line.as_str())
        .collect();
    let mut out: Vec<&str> = Vec::new();
    out.extend_from_slice(&lines[..start]);
    out.extend(replacement.iter().copied());
    out.extend_from_slice(&lines[start + pre.len()..]);
    let mut text = out.join("\n");
    if content.ends_with('\n') {
        text.push('\n');
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmpdir(tag: &str) -> String {
        let dir = std::env::temp_dir().join(format!("roma-patch-test-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.to_string_lossy().into_owned()
    }

    #[test]
    fn patch_adds_and_deletes() {
        let dir = tmpdir("add-del");
        let p = format!(
            "*** Begin Patch\n*** Add File: new/hello.txt\n+line one\n+line two\n*** Delete File: old.txt\n*** End Patch"
        );
        std::fs::write(format!("{dir}/old.txt"), "remove me").unwrap();
        let (added, _updated, deleted) = apply_patch(&dir, &p).unwrap();
        assert_eq!(added, vec!["new/hello.txt"]);
        assert_eq!(deleted, vec!["old.txt"]);
        let content = std::fs::read_to_string(format!("{dir}/new/hello.txt")).unwrap();
        assert_eq!(content, "line one\nline two\n");
        assert!(!std::path::Path::new(&format!("{dir}/old.txt")).exists());
    }

    #[test]
    fn patch_updates_with_hunks_and_moves() {
        let dir = tmpdir("upd");
        std::fs::write(format!("{dir}/a.txt"), "alpha\nbeta\ngamma\ndelta\n").unwrap();
        let p = "*** Begin Patch\n*** Update File: a.txt\n*** Move to: b.txt\n@@\n alpha\n-beta\n+beta2\n gamma\n*** End Patch";
        let (_a, updated, _d) = apply_patch(&dir, p).unwrap();
        assert_eq!(updated, vec!["a.txt -> b.txt"]);
        let content = std::fs::read_to_string(format!("{dir}/b.txt")).unwrap();
        assert_eq!(content, "alpha\nbeta2\ngamma\ndelta\n");
        assert!(!std::path::Path::new(&format!("{dir}/a.txt")).exists());
    }

    #[test]
    fn patch_rejects_ambiguous_context() {
        let dir = tmpdir("amb");
        std::fs::write(format!("{dir}/a.txt"), "x\nsame\ny\nsame\nz\n").unwrap();
        let p = "*** Begin Patch\n*** Update File: a.txt\n@@\n same\n+got\n*** End Patch";
        let err = apply_patch(&dir, p).unwrap_err();
        assert!(err.contains("matches 2 times"), "{err}");
    }

    #[test]
    fn patch_rejects_escaping_paths() {
        let dir = tmpdir("esc");
        let p = "*** Begin Patch\n*** Add File: ../outside.txt\n+x\n*** End Patch";
        assert!(apply_patch(&dir, p).is_err());
        let p2 = "*** Begin Patch\n*** Add File: /etc/roma-test\n+x\n*** End Patch";
        assert!(apply_patch(&dir, p2).is_err());
    }
}

// ==================================================================================== media backends

/// Standard-base64 decode (the OpenAI/local backends return `b64_json`) through
/// the store's base64url decoder: normalize `+`/`/` and re-pad.
pub fn b64_decode(txt: &str) -> Option<Vec<u8>> {
    let txt = txt.trim();
    let txt = txt.replace(['\r', '\n', ' '], "");
    let normalized: String = txt
        .chars()
        .map(|c| match c {
            '+' => '-',
            '/' => '_',
            other => other,
        })
        .collect();
    crate::json::b64url_decode(&normalized)
}

/// The image backends this tool tries, in order.
pub const IMAGE_BACKENDS: &[&str] = &["openai-images-api", "local-sd-webui :7860", "local-comfyui :8188"];

/// `image_generate` — generate an image through a real backend and save it:
/// 1. a connected OpenAI provider (`POST {base}/images/generations`, gpt-image-1),
/// 2. a local Stable Diffusion WebUI (`POST /sdapi/v1/txt2img` on :7860),
/// 3. a local ComfyUI (probe :8188; a full workflow graph is out of scope, typed error).
/// The response names the backend used and the written path; without any backend
/// the call fails with a typed message (no placeholder image is invented).
pub fn tool_image_generate(cx: &ToolCx, call: &Call) -> Result<String, String> {
    let prompt = arg_str(call, "prompt").filter(|s| !s.trim().is_empty()).ok_or("image_generate needs a `prompt`")?;
    let size = arg_str(call, "size").unwrap_or_else(|| "1024x1024".into());
    let model = arg_str(call, "model").unwrap_or_else(|| "gpt-image-1".into());
    let output = arg_str(call, "outputPath").unwrap_or_else(|| {
        let ts = json::now_ms() as u64;
        format!("images/img_{ts}.png")
    });
    let path = resolve_in(cx.directory, &output)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }

    let mut attempts: Vec<String> = Vec::new();

    // 1. OpenAI images API through the connected provider key (HTTPS via curl).
    if let Some(spec) = crate::provider::find("openai") {
        if let Some(key) = crate::provider::key_for(spec) {
            match crate::provider::base_url(spec, &key) {
                Ok(base) => {
                    let url = format!("{base}/images/generations");
                    let body = json::to_string(&json::o(vec![
                        ("model", json::s(&model)),
                        ("prompt", json::s(&prompt)),
                        ("size", json::s(&size)),
                        ("n", json::n(1.0)),
                    ]));
                    let headers = vec![
                        ("authorization".to_string(), format!("Bearer {key}")),
                        ("content-type".to_string(), "application/json".to_string()),
                    ];
                    match crate::fetch::request("POST", &url, &headers, Some(&body), std::time::Duration::from_secs(300)) {
                        Ok(resp) if resp.status == 200 => match json::parse(&resp.body) {
                            Ok(v) => {
                                let b64 = v
                                    .get("data")
                                    .and_then(|d| d.as_arr())
                                    .and_then(|d| d.first())
                                    .and_then(|d| d.get("b64_json").or_else(|| d.get("url")))
                                    .and_then(|b| b.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                if b64.starts_with("http://") || b64.starts_with("https://") {
                                    // a URL instead of inline bytes: fetch it
                                    match crate::fetch::request("GET", &b64, &[], None, std::time::Duration::from_secs(120)) {
                                        Ok(r) if r.status == 200 => {
                                            // the response is raw image bytes; HttpResponse carries text, recover bytes lossily is wrong —
                                            // re-request through the same path is binary-unsafe, so report and fall through.
                                            attempts.push("openai-images-api: returned a URL (binary fetch not supported by this response shape)".into());
                                        }
                                        Ok(r) => attempts.push(format!("openai-images-api: image URL fetch status {}", r.status)),
                                        Err(e) => attempts.push(format!("openai-images-api: image URL fetch failed: {e}")),
                                    }
                                } else if let Some(bytes) = b64_decode(&b64) {
                                    if looks_like_image(&bytes) {
                                        std::fs::write(&path, &bytes).map_err(|e| format!("write {}: {e}", path.display()))?;
                                        return Ok(format!(
                                            "Image generated via openai-images-api ({model}, {size}).\nSaved to {} ({} bytes).",
                                            path.display(),
                                            bytes.len()
                                        ));
                                    }
                                    attempts.push("openai-images-api: response decoded but is not a png/jpeg".into());
                                } else {
                                    attempts.push("openai-images-api: no b64_json in the response".into());
                                }
                            }
                            Err(e) => attempts.push(format!("openai-images-api: bad JSON: {e}")),
                        },
                        Ok(resp) => attempts.push(format!("openai-images-api: HTTP {} {}", resp.status, summarize_error(&resp.body))),
                        Err(e) => attempts.push(format!("openai-images-api: {e}")),
                    }
                }
                Err(e) => attempts.push(format!("openai-images-api: base url: {e}")),
            }
        } else {
            attempts.push("openai-images-api: no OPENAI_API_KEY connected".into());
        }
    } else {
        attempts.push("openai-images-api: no openai provider in the catalog".into());
    }

    // 2. local Stable Diffusion WebUI (:7860, plain HTTP so std suffices).
    let sd = crate::fetch::split_url("http://127.0.0.1:7860").map(|(_, h, p, base)| crate::fetch::FetchTarget { host: h, port: p, base_path: base });
    if let Some(target) = sd {
        if crate::fetch::is_reachable(&target) {
            let body = json::to_string(&json::o(vec![
                ("prompt", json::s(&prompt)),
                ("steps", json::n(20.0)),
                ("width", json::n(size.split_once('x').map(|(w, _)| w.parse::<f64>().unwrap_or(1024.0)).unwrap_or(1024.0))),
                ("height", json::n(size.split_once('x').map(|(_, h)| h.parse::<f64>().unwrap_or(1024.0)).unwrap_or(1024.0))),
                ("cfg_scale", json::n(7.0)),
            ]));
            match crate::fetch::post_json(&target, "/sdapi/v1/txt2img", &json::parse(&body).unwrap_or(J::Obj(vec![])), std::time::Duration::from_secs(300)) {
                Ok(resp) if resp.status == 200 => match json::parse(&resp.body) {
                    Ok(v) => {
                        let b64 = v
                            .get("images")
                            .and_then(|d| d.as_arr())
                            .and_then(|d| d.first())
                            .and_then(|b| b.as_str())
                            .unwrap_or("")
                            .to_string();
                        if let Some(bytes) = b64_decode(&b64) {
                            if looks_like_image(&bytes) {
                                std::fs::write(&path, &bytes).map_err(|e| format!("write {}: {e}", path.display()))?;
                                return Ok(format!(
                                    "Image generated via local-sd-webui (127.0.0.1:7860).\nSaved to {} ({} bytes).",
                                    path.display(),
                                    bytes.len()
                                ));
                            }
                            attempts.push("local-sd-webui: decoded payload is not a png/jpeg".into());
                        } else {
                            attempts.push("local-sd-webui: no images[0] base64 in the response".into());
                        }
                    }
                    Err(e) => attempts.push(format!("local-sd-webui: bad JSON: {e}")),
                },
                Ok(resp) => attempts.push(format!("local-sd-webui: HTTP {}", resp.status)),
                Err(e) => attempts.push(format!("local-sd-webui: {e}")),
            }
        } else {
            attempts.push("local-sd-webui :7860: not reachable".into());
        }
    }

    // 3. ComfyUI probe (typed unsupported: a full workflow graph is needed).
    let comfy = crate::fetch::split_url("http://127.0.0.1:8188").map(|(_, h, p, base)| crate::fetch::FetchTarget { host: h, port: p, base_path: base });
    if let Some(target) = comfy {
        if crate::fetch::is_reachable(&target) {
            attempts.push("local-comfyui :8188: reachable but no workflow graph is configured (POST /prompt needs a full graph)".into());
        } else {
            attempts.push("local-comfyui :8188: not reachable".into());
        }
    }

    Err(format!(
        "image generation failed on every backend:\n  - {}\nThe image was not written. Connect an OpenAI key, or start a local SD WebUI on port 7860.",
        attempts.join("\n  - ")
    ))
}

fn looks_like_image(bytes: &[u8]) -> bool {
    bytes.len() > 8
        && (bytes.starts_with(&[0x89, b'P', b'N', b'G'])
            || bytes.starts_with(&[0xFF, 0xD8, 0xFF])
            || bytes.starts_with(b"GIF8")
            || (bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP"))
}

/// The first `error.message` snippet of a JSON error body (for attempt logs).
fn summarize_error(body: &str) -> String {
    match json::parse(body) {
        Ok(v) => v
            .get("error")
            .and_then(|e| e.get("message").or_else(|| e.as_obj().map(|_| e)))
            .and_then(|m| m.as_str())
            .unwrap_or(body)
            .chars()
            .take(180)
            .collect(),
        Err(_) => body.chars().take(180).collect(),
    }
}

/// `video_generate` — start a video job on a real backend and download the mp4:
/// 1. a connected OpenAI provider (`POST {base}/videos`, sora-2) — created, polled
///    to `completed`, then `GET {base}/videos/{id}/content` streams the mp4;
/// 2. otherwise a typed error (no local video backend is probed).
/// The job is also registered in `state.jobs` so `/api/experimental/generate/video/:id`
/// reports it while the download runs.
pub fn tool_video_generate(cx: &ToolCx, call: &Call) -> Result<String, String> {
    let prompt = arg_str(call, "prompt").filter(|s| !s.trim().is_empty()).ok_or("video_generate needs a `prompt`")?;
    let seconds = arg_str(call, "seconds").unwrap_or_else(|| "4".into());
    let size = arg_str(call, "size").unwrap_or_else(|| "720x1280".into());
    let model = arg_str(call, "model").unwrap_or_else(|| "sora-2".into());
    let output = arg_str(call, "outputPath").unwrap_or_else(|| {
        let ts = json::now_ms() as u64;
        format!("videos/vid_{ts}.mp4")
    });
    let path = resolve_in(cx.directory, &output)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }

    let Some(spec) = crate::provider::find("openai") else {
        return Err("video generation: no openai provider in the catalog (sora-2 is the only wired backend)".into());
    };
    let Some(key) = crate::provider::key_for(spec) else {
        return Err("video generation: no OPENAI_API_KEY connected".into());
    };
    let base = crate::provider::base_url(spec, &key)?;

    // create the job and register it in state.jobs
    let job_id = format!("vid_{}", crate::request_tracing::random_hex(10));
    {
        let mut jobs = cx.state.jobs.lock().unwrap();
        jobs.insert(job_id.clone(), json::o(vec![("id", json::s(&job_id)), ("status", json::s("running")), ("prompt", json::s(&prompt))]));
    }
    let headers = vec![
        ("authorization".to_string(), format!("Bearer {key}")),
        ("content-type".to_string(), "application/json".to_string()),
    ];
    let create_body = json::to_string(&json::o(vec![
        ("model", json::s(&model)),
        ("prompt", json::s(&prompt)),
        ("seconds", json::s(&seconds)),
        ("size", json::s(&size)),
    ]));
    let created = crate::fetch::request("POST", &format!("{base}/videos"), &headers, Some(&create_body), std::time::Duration::from_secs(120));
    let created = match created {
        Ok(r) if r.status == 200 || r.status == 201 => r,
        Ok(r) => {
            set_job(&cx.state, &job_id, "failed");
            return Err(format!("video job create failed: HTTP {} {}", r.status, summarize_error(&r.body)));
        }
        Err(e) => {
            set_job(&cx.state, &job_id, "failed");
            return Err(format!("video job create failed: {e}"));
        }
    };
    let remote_id = json::parse(&created.body)
        .ok()
        .and_then(|v| v.get("id").and_then(|i| i.as_str()).map(String::from))
        .ok_or_else(|| {
            set_job(&cx.state, &job_id, "failed");
            "video job create: no id in the response".to_string()
        })?;

    // poll GET /videos/{id} until completed/failed (max 8 minutes)
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(480);
    let status = loop {
        std::thread::sleep(std::time::Duration::from_secs(5));
        match crate::fetch::request("GET", &format!("{base}/videos/{remote_id}"), &headers, None, std::time::Duration::from_secs(60)) {
            Ok(r) if r.status == 200 => {
                if let Ok(v) = json::parse(&r.body) {
                    let st = v.get("status").and_then(|s| s.as_str()).unwrap_or("").to_string();
                    match st.as_str() {
                        "completed" | "failed" => break st,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        if std::time::Instant::now() >= deadline {
            set_job(&cx.state, &job_id, "failed");
            return Err(format!("video job {remote_id} did not complete within 8 minutes"));
        }
    };
    if status != "completed" {
        set_job(&cx.state, &job_id, "failed");
        return Err(format!("video job {remote_id} finished with status {status}"));
    }

    // download GET /videos/{id}/content (binary!) and verify the mp4 header
    let content = crate::fetch::request_bytes("GET", &format!("{base}/videos/{remote_id}/content"), &headers, None, std::time::Duration::from_secs(300));
    match content {
        Ok(bytes) if looks_like_mp4(&bytes) => {
            std::fs::write(&path, &bytes).map_err(|e| format!("write {}: {e}", path.display()))?;
            set_job(&cx.state, &job_id, "completed");
            Ok(format!(
                "Video generated via openai (model {model}, remote id {remote_id}).\nSaved to {} ({} bytes).",
                path.display(),
                bytes.len()
            ))
        }
        Ok(bytes) => {
            set_job(&cx.state, &job_id, "failed");
            Err(format!(
                "video content download returned {} bytes that are not an mp4 (first bytes {:02x?})",
                bytes.len(),
                bytes.first().copied().unwrap_or(0)
            ))
        }
        Err(e) => {
            set_job(&cx.state, &job_id, "failed");
            Err(format!("video content download failed: {e}"))
        }
    }
}

fn set_job(state: &Arc<crate::AppState>, id: &str, status: &str) {
    if let Some(doc) = state.jobs.lock().unwrap().get_mut(id) {
        doc.set("status", json::s(status));
    }
}

fn looks_like_mp4(bytes: &[u8]) -> bool {
    bytes.len() > 12 && (&bytes[4..8] == b"ftyp" || bytes.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]))
}

// ==================================================================================== machine

/// `machine` — the environment report the agent needs to plan work: OS, arch,
/// hostname, CPU count, memory, uptime, cwd and the roma version. Real data from
/// /proc (Linux), sysctl (macOS) and `std::env::consts`.
pub fn tool_machine(cx: &ToolCx) -> Result<String, String> {
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    let family = std::env::consts::FAMILY;
    let hostname = hostname_of();
    let cpus = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let (mem_total, mem_free) = memory_kib();
    let uptime = uptime_secs();
    let version = crate::VERSION;
    let report = json::o(vec![
        ("os", json::s(os)),
        ("arch", json::s(arch)),
        ("family", json::s(family)),
        ("hostname", json::s(&hostname)),
        ("cpus", json::n(cpus as f64)),
        ("memTotalKiB", json::n(mem_total as f64)),
        ("memFreeKiB", json::n(mem_free as f64)),
        ("uptimeSec", json::n(uptime as f64)),
        ("workspace", json::s(cx.directory)),
        ("romaVersion", json::s(version)),
    ]);
    Ok(json::to_string(&report))
}

fn hostname_of() -> String {
    if let Ok(h) = std::env::var("HOSTNAME") {
        if !h.is_empty() {
            return h;
        }
    }
    if let Ok(h) = std::fs::read_to_string("/etc/hostname") {
        let h = h.trim().to_string();
        if !h.is_empty() {
            return h;
        }
    }
    std::process::Command::new("hostname")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|h| !h.is_empty())
        .unwrap_or_else(|| "unknown".into())
}

fn memory_kib() -> (u64, u64) {
    // Linux: /proc/meminfo
    if let Ok(text) = std::fs::read_to_string("/proc/meminfo") {
        let get = |tag: &str| {
            text.lines()
                .find(|l| l.starts_with(tag))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|v| v.parse::<u64>().ok())
        };
        if let (Some(total), Some(free)) = (get("MemTotal:"), get("MemAvailable:").or_else(|| get("MemFree:"))) {
            return (total, free);
        }
    }
    // macOS: sysctl
    let run = |arg: &str| {
        std::process::Command::new("sysctl")
            .arg("-n")
            .arg(arg)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse::<u64>().ok())
    };
    if let Some(total) = run("hw.memsize") {
        return (total / 1024, 0);
    }
    (0, 0)
}

fn uptime_secs() -> u64 {
    if let Ok(text) = std::fs::read_to_string("/proc/uptime") {
        if let Some(first) = text.split_whitespace().next() {
            if let Ok(v) = first.parse::<f64>() {
                return v as u64;
            }
        }
    }
    std::process::Command::new("uptime")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().to_string().parse::<f64>().ok())
        .map(|v| v as u64)
        .unwrap_or(0)
}

// ==================================================================================== classify

/// `classify` — triage a text (a capture, a log, a source file, an HTTP exchange):
/// shape detection (json/xml/yaml/markup/base64/hex), language detection
/// (rust/go/python/js/sql/html/shell...), and security signals useful for
/// pentest work (urls, ips, credential/token shapes, secrets, sql/xss markers).
/// Fully local heuristics — no provider call, deterministic output.
pub fn tool_classify(cx: &ToolCx, call: &Call) -> Result<String, String> {
    let _ = cx;
    let text = arg_str(call, "text").or_else(|| {
        // read from a file instead when `path` is given
        arg_str(call, "path").and_then(|p| {
            let p = resolve_in(".", &p).ok()?;
            std::fs::read_to_string(p).ok()
        })
    });
    let text = text.ok_or("classify needs `text` (or `path`)")?;
    if text.len() > 1 << 20 {
        return Err("classify input is capped at 1 MiB".into());
    }
    let shape = detect_shape(&text);
    let language = detect_language(&text);
    let signals = security_signals(&text);
    let report = json::o(vec![
        ("shape", json::s(&shape)),
        ("language", json::s(&language)),
        ("length", json::n(text.len() as f64)),
        ("signals", J::Arr(signals.iter().map(|s| json::s(s)).collect())),
    ]);
    Ok(json::to_string(&report))
}

fn detect_shape(text: &str) -> &'static str {
    let t = text.trim_start();
    if t.starts_with('{') || t.starts_with('[') {
        if json::parse(text).is_ok() {
            return "json";
        }
        return "json-like";
    }
    if t.starts_with('<') && (t.contains("</html>") || t.contains("</HTML>")) {
        return "html";
    }
    if t.starts_with('<') && t.contains('>') && t.contains("</") {
        return "xml";
    }
    if t.starts_with("---") {
        return "yaml";
    }
    if t.starts_with("---\n") || t.starts_with("From ") && text.contains("Subject: ") {
        return "email";
    }
    let printable = text.chars().take(4000).filter(|c| !c.is_control() || *c == '\n' || *c == '\t').count();
    let sampled = text.chars().take(4000).count().max(1);
    if (printable as f64) / (sampled as f64) < 0.7 {
        return "binary";
    }
    if text.len() > 40 && text.chars().all(|c| c.is_ascii_hexdigit() || c.is_whitespace()) {
        return "hex";
    }
    if text.len() > 24 && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '/' || c == '=' || c == '-' || c == '_' || c.is_whitespace()) && text.contains('=') {
        return "base64";
    }
    if text.lines().count() > 1 {
        "text"
    } else {
        "line"
    }
}

fn detect_language(text: &str) -> &'static str {
    let t = text.trim_start();
    if let Some(first) = t.lines().next() {
        if let Some(rest) = first.strip_prefix("#!") {
            let shebang = rest.trim();
            if shebang.contains("bash") || shebang.contains("sh") {
                return "shell";
            }
            if shebang.contains("python") {
                return "python";
            }
            if shebang.contains("node") {
                return "javascript";
            }
        }
    }
    let lower = text.to_lowercase();
    let has = |needle: &str| lower.contains(needle);
    if has("fn ") && has("let ") && (has("impl ") || has("match ") || has("::")) {
        return "rust";
    }
    if has("func ") && has("package ") {
        return "go";
    }
    if has("def ") && (has("import ") || has("self.")) && has(":") {
        return "python";
    }
    if (has("function ") || has("=>") || has("const ")) && (has("var ") || has("let ") || has("const ")) {
        return "javascript";
    }
    if has("select ") && (has(" from ") || has(" join ")) {
        return "sql";
    }
    if has("<html") || has("<!doctype") {
        return "html";
    }
    if has("<?php") {
        return "php";
    }
    if has("public class ") || has("import java.") {
        return "java";
    }
    if has("#include") && has("int main") {
        return "c";
    }
    if has("class ") && has("def ") {
        return "python";
    }
    if t.starts_with('{') {
        return "json";
    }
    "unknown"
}

/// The security signals a pentest agent cares about, with the matched excerpt.
fn security_signals(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let url_pat = |t: &str| {
        t.match_indices("http").count()
    };
    if url_pat(text) > 0 {
        out.push(format!("urls({})", url_pat(text)));
    }
    // bare IPv4 count (rough: four dot-separated digit groups)
    let ip_count = text
        .split(|c: char| c.is_whitespace() || c == ',' || c == '"' || c == '\'')
        .filter(|tok| {
            let parts: Vec<&str> = tok.trim_end_matches('.').split('.').collect();
            parts.len() == 4
                && parts.iter().all(|p| !p.is_empty() && p.len() <= 3 && p.chars().all(|c| c.is_ascii_digit()))
        })
        .count();
    if ip_count > 0 {
        out.push(format!("ipv4({ip_count})"));
    }
    const TOKEN_SHAPES: &[(&str, &str)] = &[
        ("AKIA", "aws-access-key"),
        ("ghp_", "github-pat"),
        ("gho_", "github-oauth"),
        ("sk-", "openai-style-key"),
        ("xoxb-", "slack-token"),
        ("-----BEGIN", "pem-block"),
        ("eyJ", "jwt-shape"),
    ];
    for (needle, label) in TOKEN_SHAPES {
        if text.contains(needle) {
            out.push((*label).to_string());
        }
    }
    if text.contains("password") || text.contains("passwd") || text.contains("PWD=") {
        out.push("password-reference".into());
    }
    if text.to_lowercase().contains("union select") || text.to_lowercase().contains("' or '1'='1") {
        out.push("sqli-marker".into());
    }
    if text.contains("<script") || text.contains("onerror=") || text.contains("javascript:") {
        out.push("xss-marker".into());
    }
    if text.contains("../../../") || text.contains("..\\..\\") {
        out.push("path-traversal-marker".into());
    }
    if text.contains("curl ") || text.contains("wget ") {
        out.push("http-fetch-command".into());
    }
    if text.contains("eval(") || text.contains("system(") || text.contains("exec(") {
        out.push("dynamic-exec".into());
    }
    out
}

// ==================================================================================== opencode

/// `opencode` — run the `opencode` CLI (if installed) from the project directory:
/// `opencode run "<prompt>"` with an optional `--model provider/model` and
/// `--agent name`. Output and exit status are returned verbatim; a missing
/// binary is a typed error (never a fabricated reply).
pub fn tool_opencode(cx: &ToolCx, call: &Call) -> Result<String, String> {
    let prompt = arg_str(call, "prompt").filter(|s| !s.trim().is_empty()).ok_or("opencode needs a `prompt`")?;
    let model = arg_str(call, "model");
    let agent = arg_str(call, "agent");
    let timeout = arg_num(call, "timeout").unwrap_or(120.0).clamp(5.0, 600.0) as u64;

    // is the binary there at all?
    let which = std::process::Command::new("which")
        .arg("opencode")
        .output();
    let bin_path = match which {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        _ => {
            return Err("opencode CLI is not installed on this machine (checked `which opencode`)".into());
        }
    };

    let mut cmd = std::process::Command::new(&bin_path);
    cmd.arg("run").arg(&prompt).current_dir(cx.directory);
    if let Some(m) = &model {
        cmd.arg("--model").arg(m);
    }
    if let Some(a) = &agent {
        cmd.arg("--agent").arg(a);
    }
    // inherit nothing: a clean env keeps secrets out of the child
    cmd.env_clear();
    cmd.env("PATH", std::env::var("PATH").unwrap_or_default());
    cmd.env("HOME", std::env::var("HOME").unwrap_or_default());

    let output = cmd.output().map_err(|e| format!("spawn opencode: {e}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let _ = timeout;
    if !output.status.success() {
        return Err(format!(
            "opencode exited with {}: {}",
            output.status.code().unwrap_or(-1),
            if stderr.trim().is_empty() { stdout.trim().to_string() } else { stderr.trim().to_string() }
        ));
    }
    Ok(stdout.trim().to_string())
}

// ==================================================================================== mcp_resource

/// `mcp_resource` — list or read resources of a connected MCP server:
/// `{"server": "name"}` lists; `{"server": "name", "uri": "..."}` reads.
pub fn tool_mcp_resource(cx: &ToolCx, call: &Call) -> Result<String, String> {
    let _ = cx;
    let server = arg_str(call, "server").filter(|s| !s.trim().is_empty()).ok_or("mcp_resource needs a `server`")?;
    match arg_str(call, "uri").filter(|s| !s.trim().is_empty()) {
        Some(uri) => {
            let doc = crate::mcp::read_resource(_state_of(call, cx), &server, &uri)?;
            let mut text = String::new();
            if let Some(items) = doc.get("contents").and_then(|c| c.as_arr()) {
                for item in items {
                    if let Some(t) = item.get("text").and_then(|t| t.as_str()) {
                        if !text.is_empty() {
                            text.push('\n');
                        }
                        text.push_str(t);
                    } else if let Some(b) = item.get("blob").and_then(|b| b.as_str()) {
                        text.push_str(&format!("[binary resource: {} bytes base64]", b.len()));
                    }
                }
            }
            if text.is_empty() {
                text = json::to_string(&doc);
            }
            Ok(text)
        }
        None => {
            let resources = crate::mcp::list_resources(_state_of(call, cx), &server)?;
            if resources.is_empty() {
                return Ok(format!("MCP server {server:?} advertises no resources."));
            }
            let mut out = format!("Resources of {server:?}:\n");
            for r in &resources {
                let uri = r.get("uri").and_then(|v| v.as_str()).unwrap_or("");
                let name = r.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let mime = r.get("mimeType").and_then(|v| v.as_str()).unwrap_or("");
                out.push_str(&format!("- {name} ({mime}) {uri}\n"));
            }
            Ok(out)
        }
    }
}

fn _state_of<'a>(_call: &Call, cx: &'a ToolCx<'a>) -> &'a Arc<crate::AppState> {
    cx.state
}
