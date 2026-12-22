//! The engine task store (Roma: db/db.rs, the subset the server layer
//! uses, re-based onto roma): task rows in a registry, goals / intents /
//! facts / hints via the `agent` folder registries keyed by
//! `task-{id}`, findings via the finding recorder, conversations and LLM
//! call records as registry slots. Process-local by design — the persistent
//! side of a roma session stays in the roma store and the SQL memory.

use super::constants as c;
use super::RomaError;
use romacode_server::agent::finding_recorder::FindingRecorder;
use romacode_server::agent::runinfo::{registry_get, registry_push, registry_set, Registry};
use romacode_server::json::{self, J};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

fn tasks_cell() -> &'static Registry {
    static CELL: OnceLock<Registry> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(HashMap::new()))
}

/// One engine task row.
#[derive(Debug, Clone)]
pub struct TaskRow {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub goal: String,
    pub status: String,
    pub paused: bool,
    pub exploration_id: i64,
    pub session_id: String,
    pub llm_profile_id: String,
    pub created_at: String,
    pub updated_at: String,
}

impl TaskRow {
    pub fn is_finished(&self) -> bool {
        matches!(self.status.as_str(), c::TASK_DONE | c::TASK_FAILED | c::TASK_TIMEOUT)
    }

    pub fn doc(&self) -> J {
        json::o(vec![
            ("id", json::n(self.id as f64)),
            ("name", json::s(&self.name)),
            ("description", json::s(&self.description)),
            ("goal", json::s(&self.goal)),
            ("status", json::s(&self.status)),
            ("paused", json::b(self.paused)),
            ("exploration_id", json::n(self.exploration_id as f64)),
            ("sessionID", json::s(&self.session_id)),
            ("created_at", json::s(&self.created_at)),
            ("updated_at", json::s(&self.updated_at)),
        ])
    }
}

/// The exploration graph node the engine layer reads back (a projection of
/// the agent-folder registries).
#[derive(Debug, Clone)]
pub struct NodeRow {
    pub id: i64,
    pub kind: String,
    pub payload: String,
    pub state: String,
    pub priority: i64,
    pub origin: String,
}

#[derive(Debug, Clone)]
pub struct FindingRow {
    pub id: i64,
    pub task_id: i64,
    pub vulnclass: String,
    pub name: String,
    pub severity: String,
    pub summary: String,
    pub evidence: String,
    pub worker: String,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct ActivityRow {
    pub id: i64,
    pub worker: String,
    pub kind: String,
    pub tool: String,
    pub is_error: bool,
    pub summary: String,
    pub detail: String,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct ConversationRow {
    pub id: i64,
    pub agent_key: String,
    pub title: String,
    pub updated_at: String,
}

#[derive(Debug, Clone)]
pub struct LlmRecordRow {
    pub id: i64,
    pub ts: String,
    pub model: String,
    pub profile_name: String,
    pub session_id: String,
    pub task_id: String,
    pub worker: String,
    pub latency_ms: i64,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub status: String,
    pub error: String,
}

/// One user account (the registry projection of migration 0029's `users`
/// table). The password itself is never kept in the registry: only whether
/// one is set (`password_set`), so no secret can leak through the API docs.
#[derive(Debug, Clone)]
pub struct UserRow {
    pub id: i64,
    pub username: String,
    pub display_name: String,
    pub email: String,
    pub password_set: bool,
    pub source: String,
    pub is_break_glass: bool,
    pub disabled_at: String,
    pub created_at: String,
    pub updated_at: String,
}

impl UserRow {
    pub fn doc(&self) -> J {
        json::o(vec![
            ("id", json::n(self.id as f64)),
            ("username", json::s(&self.username)),
            ("display_name", json::s(&self.display_name)),
            ("email", json::s(&self.email)),
            ("password_set", json::b(self.password_set)),
            ("source", json::s(&self.source)),
            ("is_break_glass", json::b(self.is_break_glass)),
            ("disabled", json::b(!self.disabled_at.is_empty())),
            ("disabled_at", if self.disabled_at.is_empty() { J::Null } else { json::s(&self.disabled_at) }),
            ("created_at", json::s(&self.created_at)),
            ("updated_at", json::s(&self.updated_at)),
        ])
    }

    pub fn is_disabled(&self) -> bool {
        !self.disabled_at.is_empty()
    }
}

/// The sources migration 0029's users_source_valid CHECK accepts.
pub const USER_SOURCES: [&str; 5] = ["local", "oidc", "saml", "ldap", "scim"];

/// Port of the Go `validUsername` helper (db/users.go): non-blank, no control
/// characters, at most 64 bytes, ASCII letters/digits/`-`/`_`/`.`, no leading
/// or trailing `-`. Returns the trimmed username or the reason.
pub fn valid_username(username: &str) -> Result<String, RomaError> {
    const USERNAME_MAX: usize = 64;
    let u = username.trim();
    if u.is_empty() {
        return Err(RomaError("username is required".into()));
    }
    if u.len() > USERNAME_MAX {
        return Err(RomaError(format!("username is longer than {USERNAME_MAX} bytes")));
    }
    if u.chars().any(|c| c.is_control()) {
        return Err(RomaError("username must not contain control characters".into()));
    }
    if !u.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.') {
        return Err(RomaError(
            "username may only contain ASCII letters, digits, '-', '_' and '.'".into(),
        ));
    }
    if u.starts_with('-') || u.ends_with('-') {
        return Err(RomaError("username must not start or end with '-'".into()));
    }
    Ok(u.to_string())
}

/// Store: the engine data layer (process-local registry store).
pub struct Store;

impl Store {
    /// The shared instance (the engine layer is process-wide).
    pub fn shared() -> &'static Store {
        static STORE: OnceLock<Store> = OnceLock::new();
        STORE.get_or_init(|| Store)
    }

    fn slot(&self, space: &str, key: impl std::fmt::Display) -> String {
        format!("{space}{key}")
    }

    // ---- tasks --------------------------------------------------------------

    pub fn list_tasks(&self, limit: usize) -> Result<Vec<TaskRow>, RomaError> {
        let rows = registry_get(&self.slot("", "tasks"));
        let mut tasks: Vec<TaskRow> = rows
            .iter()
            .filter_map(|t| store_rows::task_from_doc(t).ok())
            .collect();
        tasks.sort_by_key(|t| -t.id);
        tasks.truncate(limit);
        Ok(tasks)
    }

    pub fn task_count(&self) -> usize {
        registry_get(&self.slot("", "tasks")).len()
    }

    pub fn create_task(&self, name: &str, description: &str, goal: &str) -> Result<TaskRow, RomaError> {
        let mut rows = registry_get(&self.slot("", "tasks"));
        let id = rows
            .iter()
            .filter_map(|t| t.get("id").and_then(|v| v.as_f64()))
            .map(|v| v as i64)
            .max()
            .unwrap_or(0)
            + 1;
        let now = super::util::now_iso();
        let session = format!("task-{id}");
        let row = json::o(vec![
            ("id", json::n(id as f64)),
            ("name", json::s(name)),
            ("description", json::s(description)),
            ("goal", json::s(goal)),
            ("status", json::s(c::TASK_CREATED)),
            ("paused", json::b(false)),
            ("exploration_id", json::n(id as f64)),
            ("sessionID", json::s(&session)),
            ("llm_profile_id", J::Null),
            ("created_at", json::s(&now)),
            ("updated_at", json::s(&now)),
        ]);
        rows.push(row);
        registry_set(&self.slot("", "tasks"), rows);
        if !goal.trim().is_empty() {
            let _ = self.add_goal(id, goal, "operator");
        }
        self.get_task(id)?.ok_or_else(|| RomaError(format!("task {id} not found")))
    }

    pub fn get_task(&self, id: i64) -> Result<Option<TaskRow>, RomaError> {
        Ok(self
            .list_tasks(10_000)?
            .into_iter()
            .find(|t| t.id == id))
    }

    pub fn delete_task(&self, id: i64) -> Result<usize, RomaError> {
        let rows = registry_get(&self.slot("", "tasks"));
        let kept: Vec<J> = rows
            .iter()
            .filter(|t| t.get("id").and_then(|v| v.as_f64()) != Some(id as f64))
            .cloned()
            .collect();
        let n = rows.len() - kept.len();
        registry_set(&self.slot("", "tasks"), kept);
        Ok(n)
    }

    pub fn set_task_status(&self, id: i64, status: &str) -> Result<usize, RomaError> {
        let rows = registry_get(&self.slot("", "tasks"));
        let mut n = 0;
        let mut out: Vec<J> = Vec::new();
        for t in rows {
            let mut t = t;
            if t.get("id").and_then(|v| v.as_f64()) == Some(id as f64) {
                t.set("status", json::s(status));
                t.set("updated_at", json::s(&super::util::now_iso()));
                n += 1;
            }
            out.push(t);
        }
        registry_set(&self.slot("", "tasks"), out);
        Ok(n)
    }

    pub fn set_task_paused(&self, id: i64, paused: bool) -> Result<usize, RomaError> {
        let rows = registry_get(&self.slot("", "tasks"));
        let mut n = 0;
        let mut out: Vec<J> = Vec::new();
        for t in rows {
            let mut t = t;
            if t.get("id").and_then(|v| v.as_f64()) == Some(id as f64) {
                t.set("paused", json::b(paused));
                n += 1;
            }
            out.push(t);
        }
        registry_set(&self.slot("", "tasks"), out);
        Ok(n)
    }

    pub fn set_exploration_status(&self, exploration_id: i64, status: &str) -> Result<usize, RomaError> {
        self.set_task_status(exploration_id, status)
    }

    // ---- nodes (goals / intents / facts / hints) ----------------------------

    fn node_slot(&self, exploration_id: i64) -> String {
        self.slot("", format!("task-{exploration_id}"))
    }

    fn finding_slot(&self, task_id: i64) -> String {
        format!("{}::findings", self.node_slot(task_id))
    }

    pub fn add_goal(&self, exploration_id: i64, payload: &str, source: &str) -> Result<i64, RomaError> {
        let key = self.node_slot(exploration_id);
        Ok(romacode_server::agent::goals::add_goal(&key, payload, source) as i64)
    }

    pub fn add_hint(&self, exploration_id: i64, payload: &str, source: &str) -> Result<i64, RomaError> {
        let key = self.node_slot(exploration_id);
        Ok(romacode_server::agent::goals::add_hint(&key, payload, source) as i64)
    }

    pub fn add_fact(&self, exploration_id: i64, payload: &str, source: &str) -> Result<i64, RomaError> {
        let key = self.node_slot(exploration_id);
        Ok(romacode_server::agent::goals::add_fact(&key, payload, source) as i64)
    }

    pub fn add_intent(&self, exploration_id: i64, payload: &str, priority: i64, source: &str) -> Result<i64, RomaError> {
        let key = self.node_slot(exploration_id);
        Ok(romacode_server::agent::goals::add_intent(&key, payload, priority, source) as i64)
    }

    pub fn list_nodes(&self, exploration_id: i64, kinds: &[&str], limit: usize) -> Result<Vec<NodeRow>, RomaError> {
        let key = self.node_slot(exploration_id);
        let rows = registry_get(&key);
        let mut out: Vec<NodeRow> = rows
            .iter()
            .filter(|n| {
                let kind = n.get("kind").and_then(|v| v.as_str()).unwrap_or("");
                kinds.contains(&kind)
            })
            .enumerate()
            .map(|(i, n)| NodeRow {
                id: i as i64 + 1,
                kind: n.get("kind").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                payload: n.get("payload").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                state: n.get("state").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                priority: n.get("priority").and_then(|v| v.as_f64()).unwrap_or(5.0) as i64,
                origin: n.get("source").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            })
            .collect();
        out.truncate(limit);
        Ok(out)
    }

    pub fn open_intents(&self, exploration_id: i64, limit: usize) -> Result<Vec<NodeRow>, RomaError> {
        let key = self.node_slot(exploration_id);
        let rows: Vec<NodeRow> = romacode_server::agent::goals::open_intents(&key, limit)
            .iter()
            .enumerate()
            .map(|(i, n)| NodeRow {
                id: i as i64 + 1,
                kind: "intent".into(),
                payload: n.get("payload").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                state: n.get("state").and_then(|v| v.as_str()).unwrap_or("open").to_string(),
                priority: n.get("priority").and_then(|v| v.as_f64()).unwrap_or(5.0) as i64,
                origin: n.get("source").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            })
            .collect();
        Ok(rows)
    }

    pub fn claim_intent(&self, exploration_id: i64, payload: &str) -> Result<bool, RomaError> {
        let key = self.node_slot(exploration_id);
        Ok(romacode_server::agent::goals::claim_intent(&key, payload))
    }

    pub fn complete_node(&self, exploration_id: i64, payload: &str, state: &str) -> Result<bool, RomaError> {
        let key = self.node_slot(exploration_id);
        Ok(romacode_server::agent::goals::complete_node(&key, payload, state))
    }

    pub fn goals_met(&self, exploration_id: i64) -> Result<bool, RomaError> {
        let key = self.node_slot(exploration_id);
        Ok(romacode_server::agent::goals::goal_state(&key).met)
    }

    /// graph_overview: the agent folder's coldgraph document.
    pub fn graph_overview(&self, exploration_id: i64) -> Result<J, RomaError> {
        let key = self.node_slot(exploration_id);
        Ok(romacode_server::agent::coldgraph::overview(&key))
    }

    // ---- activity ------------------------------------------------------------

    pub fn record_activity(
        &self,
        exploration_id: i64,
        _node_id: Option<i64>,
        worker: &str,
        kind: &str,
        tool: &str,
        is_error: bool,
        summary: &str,
        detail: &str,
        input_tokens: i64,
        output_tokens: i64,
    ) -> Result<i64, RomaError> {
        let slot = self.slot("activity", format!("task-{exploration_id}"));
        let id = registry_push(
            &slot,
            json::o(vec![
                ("worker", json::s(worker)),
                ("kind", json::s(kind)),
                ("tool", json::s(tool)),
                ("is_error", json::b(is_error)),
                ("summary", json::s(summary)),
                ("detail", json::s(detail)),
                ("input_tokens", json::n(input_tokens as f64)),
                ("output_tokens", json::n(output_tokens as f64)),
                ("created_at", json::s(&super::util::now_iso())),
            ]),
        ) as i64;
        Ok(id)
    }

    pub fn list_activity(&self, exploration_id: i64, limit: usize) -> Result<Vec<ActivityRow>, RomaError> {
        let slot = self.slot("activity", format!("task-{exploration_id}"));
        let rows = registry_get(&slot);
        let mut out: Vec<ActivityRow> = rows
            .iter()
            .enumerate()
            .map(|(i, a)| ActivityRow {
                id: i as i64 + 1,
                worker: a.get("worker").and_then(|v| v.as_str()).unwrap_or("").into(),
                kind: a.get("kind").and_then(|v| v.as_str()).unwrap_or("").into(),
                tool: a.get("tool").and_then(|v| v.as_str()).unwrap_or("").into(),
                is_error: a.get("is_error").and_then(|v| v.as_bool()).unwrap_or(false),
                summary: a.get("summary").and_then(|v| v.as_str()).unwrap_or("").into(),
                detail: a.get("detail").and_then(|v| v.as_str()).unwrap_or("").into(),
                input_tokens: a.get("input_tokens").and_then(|v| v.as_f64()).unwrap_or(0.0) as i64,
                output_tokens: a.get("output_tokens").and_then(|v| v.as_f64()).unwrap_or(0.0) as i64,
                created_at: a.get("created_at").and_then(|v| v.as_str()).unwrap_or("").into(),
            })
            .collect();
        out.reverse();
        out.truncate(limit);
        Ok(out)
    }

    // ---- findings --------------------------------------------------------------

    fn recorder(&self, task_id: i64) -> FindingRecorder {
        FindingRecorder::new(&self.node_slot(task_id))
    }

    pub fn record_finding(
        &self,
        task_id: i64,
        _intent_id: Option<i64>,
        vulnclass: &str,
        name: &str,
        severity: &str,
        summary: &str,
        evidence: &str,
        worker: &str,
    ) -> Result<i64, RomaError> {
        let id = self
            .recorder(task_id)
            .record(vulnclass, name, severity, summary, evidence, worker);
        if id < 0 {
            return Err(RomaError("duplicate finding".into()));
        }
        Ok(id)
    }

    pub fn list_findings(&self, task_id: i64) -> Result<Vec<FindingRow>, RomaError> {
        let mut out: Vec<FindingRow> = self
            .recorder(task_id)
            .list()
            .iter()
            .enumerate()
            .map(|(i, f)| FindingRow {
                id: f.get("id").and_then(|v| v.as_f64()).unwrap_or(i as f64 + 1.0) as i64,
                task_id,
                vulnclass: f.get("vulnclass").and_then(|v| v.as_str()).unwrap_or("").into(),
                name: f.get("name").and_then(|v| v.as_str()).unwrap_or("").into(),
                severity: f.get("severity").and_then(|v| v.as_str()).unwrap_or("").into(),
                summary: f.get("summary").and_then(|v| v.as_str()).unwrap_or("").into(),
                evidence: f.get("evidence").and_then(|v| v.as_str()).unwrap_or("").into(),
                worker: f.get("worker").and_then(|v| v.as_str()).unwrap_or("").into(),
                status: f.get("state").and_then(|v| v.as_str()).unwrap_or("recorded").into(),
                created_at: f.get("at").and_then(|v| v.as_f64()).map(|t| format!("{t:.0}")).unwrap_or_default(),
            })
            .collect();
        out.truncate(500);
        Ok(out)
    }

    pub fn get_finding(&self, task_id: i64, id: i64) -> Result<Option<FindingRow>, RomaError> {
        Ok(self
            .list_findings(task_id)?
            .into_iter()
            .find(|f| f.id == id))
    }

    pub fn set_finding_status(&self, task_id: i64, id: i64, status: &str) -> Result<usize, RomaError> {
        let slot = self.finding_slot(task_id);
        let rows = registry_get(&slot);
        let mut n = 0;
        let mut out: Vec<J> = Vec::new();
        for f in rows {
            let mut f = f;
            if f.get("id").and_then(|v| v.as_f64()) == Some(id as f64) {
                f.set("state", json::s(status));
                n += 1;
            }
            out.push(f);
        }
        if n > 0 {
            registry_set(&slot, out);
        }
        Ok(n)
    }

    pub fn delete_finding(&self, task_id: i64, id: i64) -> Result<usize, RomaError> {
        let slot = self.finding_slot(task_id);
        let rows = registry_get(&slot);
        let before = rows.len();
        let kept: Vec<J> = rows
            .into_iter()
            .filter(|f| f.get("id").and_then(|v| v.as_f64()) != Some(id as f64))
            .collect();
        let removed = before - kept.len();
        if removed > 0 {
            registry_set(&slot, kept);
        }
        Ok(removed)
    }

    pub fn finding_stats(&self, task_id: i64) -> Result<Vec<(String, i64)>, RomaError> {
        let mut map: HashMap<String, i64> = HashMap::new();
        for f in self.list_findings(task_id)? {
            *map.entry(f.severity).or_insert(0) += 1;
        }
        let mut out: Vec<(String, i64)> = map.into_iter().collect();
        out.sort();
        Ok(out)
    }

    // ---- conversations ---------------------------------------------------------

    pub fn create_conversation(&self, agent_key: &str, title: &str) -> Result<i64, RomaError> {
        let slot = self.slot("", "conversations");
        let id = registry_get(&slot).len() as i64 + 1;
        registry_push(
            &slot,
            json::o(vec![
                ("id", json::n(id as f64)),
                ("agent_key", json::s(agent_key)),
                ("title", json::s(title)),
                ("updated_at", json::s(&super::util::now_iso())),
            ]),
        );
        Ok(id)
    }

    pub fn list_conversations(&self, limit: usize) -> Result<Vec<ConversationRow>, RomaError> {
        let rows = registry_get(&self.slot("", "conversations"));
        let mut out: Vec<ConversationRow> = rows
            .iter()
            .map(|cv| ConversationRow {
                id: cv.get("id").and_then(|v| v.as_f64()).unwrap_or(0.0) as i64,
                agent_key: cv.get("agent_key").and_then(|v| v.as_str()).unwrap_or("").into(),
                title: cv.get("title").and_then(|v| v.as_str()).unwrap_or("").into(),
                updated_at: cv.get("updated_at").and_then(|v| v.as_str()).unwrap_or("").into(),
            })
            .collect();
        out.reverse();
        out.truncate(limit);
        Ok(out)
    }

    pub fn append_chat_message(&self, conversation_id: i64, role: &str, text: &str) -> Result<usize, RomaError> {
        let slot = self.slot("chat", conversation_id);
        Ok(registry_push(
            &slot,
            json::o(vec![
                ("role", json::s(role)),
                ("text", json::s(text)),
                ("ts", json::s(&super::util::now_iso())),
            ]),
        ))
    }

    pub fn chat_history(&self, conversation_id: i64, limit: usize) -> Result<Vec<(String, String, String)>, RomaError> {
        let slot = self.slot("chat", conversation_id);
        let rows = registry_get(&slot);
        let mut out: Vec<(String, String, String)> = rows
            .iter()
            .map(|m| {
                (
                    m.get("role").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    m.get("text").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    m.get("ts").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                )
            })
            .collect();
        let start = out.len().saturating_sub(limit);
        Ok(out[start..].to_vec())
    }

    pub fn delete_conversation(&self, conversation_id: i64) -> Result<usize, RomaError> {
        let slot = self.slot("", "conversations");
        let rows = registry_get(&slot);
        let kept: Vec<J> = rows
            .into_iter()
            .filter(|cv| cv.get("id").and_then(|v| v.as_f64()) != Some(conversation_id as f64))
            .collect();
        let n = registry_get(&slot).len() - kept.len();
        registry_set(&slot, kept);
        Ok(n)
    }

    // ---- users -----------------------------------------------------------------
    // The engine layer's user accounts (migration 0029 projection). The
    // registry never keeps the password itself — only whether one is set —
    // and sessions/identities stay on the persistent side
    // (crates/db/db/users.rs) until login moves onto the tables; these rows
    // serve the operator-facing list / get / create / update / disable.

    pub fn create_user(
        &self,
        username: &str,
        display_name: &str,
        email: &str,
        has_password: bool,
        source: &str,
    ) -> Result<UserRow, RomaError> {
        let username = valid_username(username)?;
        if !USER_SOURCES.contains(&source) {
            return Err(RomaError(format!("invalid user source {source:?}")));
        }
        let rows = registry_get(&self.slot("", "users"));
        if rows.iter().any(|u| {
            u.get("username").and_then(|v| v.as_str()).unwrap_or("").eq_ignore_ascii_case(&username)
        }) {
            // (case-insensitive: uq_users_username_lower parity)
            return Err(RomaError("username already exists".into()));
        }
        let id = rows
            .iter()
            .filter_map(|u| u.get("id").and_then(|v| v.as_f64()))
            .map(|v| v as i64)
            .max()
            .unwrap_or(0)
            + 1;
        let now = super::util::now_iso();
        registry_push(
            &self.slot("", "users"),
            json::o(vec![
                ("id", json::n(id as f64)),
                ("username", json::s(&username)),
                ("display_name", json::s(display_name)),
                ("email", json::s(email)),
                ("password_set", json::b(has_password)),
                ("source", json::s(source)),
                ("is_break_glass", json::b(false)),
                ("disabled_at", J::Null),
                ("created_at", json::s(&now)),
                ("updated_at", json::s(&now)),
            ]),
        );
        Ok(UserRow {
            id,
            username,
            display_name: display_name.to_string(),
            email: email.to_string(),
            password_set: has_password,
            source: source.to_string(),
            is_break_glass: false,
            disabled_at: String::new(),
            created_at: now.clone(),
            updated_at: now,
        })
    }

    pub fn list_users(&self, limit: usize) -> Result<Vec<UserRow>, RomaError> {
        let mut out: Vec<UserRow> = registry_get(&self.slot("", "users"))
            .iter()
            .filter_map(|u| store_rows::user_from_doc(u))
            .collect();
        out.sort_by_key(|u| u.id);
        out.truncate(limit);
        Ok(out)
    }

    pub fn get_user(&self, id: i64) -> Result<Option<UserRow>, RomaError> {
        Ok(registry_get(&self.slot("", "users"))
            .iter()
            .filter_map(|u| store_rows::user_from_doc(u))
            .find(|u| u.id == id))
    }

    /// update_user touches only the two editable fields (+ updated_at); the
    /// source, username and flags are immutable through this surface.
    pub fn update_user(
        &self,
        id: i64,
        display_name: &str,
        email: &str,
    ) -> Result<usize, RomaError> {
        let slot = self.slot("", "users");
        let rows = registry_get(&slot);
        let mut n = 0;
        let mut out: Vec<J> = Vec::new();
        for u in rows {
            let mut u = u;
            if u.get("id").and_then(|v| v.as_f64()) == Some(id as f64) {
                u.set("display_name", json::s(display_name));
                u.set("email", json::s(email));
                u.set("updated_at", json::s(&super::util::now_iso()));
                n += 1;
            }
            out.push(u);
        }
        registry_set(&slot, out);
        Ok(n)
    }

    /// set_user_disabled is the soft-disable path (disabled_at set/cleared).
    /// Disabling also flips the password gate off: a disabled account cannot
    /// sign in once login reads these tables.
    pub fn set_user_disabled(&self, id: i64, disabled: bool) -> Result<usize, RomaError> {
        let slot = self.slot("", "users");
        let rows = registry_get(&slot);
        let mut n = 0;
        let mut out: Vec<J> = Vec::new();
        let now = super::util::now_iso();
        for u in rows {
            let mut u = u;
            if u.get("id").and_then(|v| v.as_f64()) == Some(id as f64) {
                let already = u
                    .get("disabled_at")
                    .map(|v| !matches!(v, J::Null))
                    .unwrap_or(false);
                if disabled != already {
                    if disabled {
                        u.set("disabled_at", json::s(&now));
                    } else {
                        u.set("disabled_at", J::Null);
                    }
                    u.set("updated_at", json::s(&now));
                    n += 1;
                }
            }
            out.push(u);
        }
        registry_set(&slot, out);
        Ok(n)
    }

    pub fn delete_user(&self, id: i64) -> Result<usize, RomaError> {
        let slot = self.slot("", "users");
        let rows = registry_get(&slot);
        let kept: Vec<J> = rows
            .into_iter()
            .filter(|u| u.get("id").and_then(|v| v.as_f64()) != Some(id as f64))
            .collect();
        let n = registry_get(&slot).len() - kept.len();
        registry_set(&slot, kept);
        Ok(n)
    }

    // ---- llm call records ------------------------------------------------------

    pub fn record_llm_call(
        &self,
        model: &str,
        profile: &str,
        session_id: &str,
        task_id: &str,
        worker: &str,
        latency_ms: i64,
        input_tokens: i64,
        output_tokens: i64,
        status: &str,
        error: &str,
    ) -> Result<usize, RomaError> {
        Ok(registry_push(
            &self.slot("", "llm_records"),
            json::o(vec![
                ("model", json::s(model)),
                ("profile_name", json::s(profile)),
                ("session_id", json::s(session_id)),
                ("task_id", json::s(task_id)),
                ("worker", json::s(worker)),
                ("latency_ms", json::n(latency_ms as f64)),
                ("input_tokens", json::n(input_tokens as f64)),
                ("output_tokens", json::n(output_tokens as f64)),
                ("status", json::s(status)),
                ("error", json::s(error)),
                ("ts", json::s(&super::util::now_iso())),
            ]),
        ))
    }

    pub fn list_llm_records(&self, limit: usize) -> Result<Vec<LlmRecordRow>, RomaError> {
        let rows = registry_get(&self.slot("", "llm_records"));
        let mut out: Vec<LlmRecordRow> = rows
            .iter()
            .enumerate()
            .map(|(i, r)| LlmRecordRow {
                id: i as i64 + 1,
                ts: r.get("ts").and_then(|v| v.as_str()).unwrap_or("").into(),
                model: r.get("model").and_then(|v| v.as_str()).unwrap_or("").into(),
                profile_name: r.get("profile_name").and_then(|v| v.as_str()).unwrap_or("").into(),
                session_id: r.get("session_id").and_then(|v| v.as_str()).unwrap_or("").into(),
                task_id: r.get("task_id").and_then(|v| v.as_str()).unwrap_or("").into(),
                worker: r.get("worker").and_then(|v| v.as_str()).unwrap_or("").into(),
                latency_ms: r.get("latency_ms").and_then(|v| v.as_f64()).unwrap_or(0.0) as i64,
                input_tokens: r.get("input_tokens").and_then(|v| v.as_f64()).unwrap_or(0.0) as i64,
                output_tokens: r.get("output_tokens").and_then(|v| v.as_f64()).unwrap_or(0.0) as i64,
                status: r.get("status").and_then(|v| v.as_str()).unwrap_or("").into(),
                error: r.get("error").and_then(|v| v.as_str()).unwrap_or("").into(),
            })
            .collect();
        out.reverse();
        out.truncate(limit);
        Ok(out)
    }

    pub fn llm_usage_summary(&self) -> Result<J, RomaError> {
        let rows = self.list_llm_records(10_000)?;
        let input: i64 = rows.iter().map(|r| r.input_tokens).sum();
        let output: i64 = rows.iter().map(|r| r.output_tokens).sum();
        Ok(json::o(vec![
            ("calls", json::n(rows.len() as f64)),
            ("input_tokens", json::n(input as f64)),
            ("output_tokens", json::n(output as f64)),
        ]))
    }

    /// exec stands in for the SQL `exec`: only the engine's own mutations are
    /// supported; anything else is reported (never silently ignored).
    pub fn exec(&self, sql: &str, _params: &[&dyn std::fmt::Debug]) -> Result<usize, RomaError> {
        if sql.contains("DELETE FROM llm_records") {
            registry_set(&self.slot("", "llm_records"), vec![]);
            return Ok(1);
        }
        Err(RomaError(format!("unsupported engine exec: {sql}")))
    }
}

/// Doc -> TaskRow (inverse of `TaskRow::doc`).
pub mod store_rows {
    use super::{UserRow, USER_SOURCES};
    use super::TaskRow;
    use romacode_server::json::J;

    /// Doc -> UserRow (inverse of `UserRow::doc`); rows the users store did
    /// not write are skipped, and an unknown source falls back to 'local'.
    pub fn user_from_doc(u: &J) -> Option<UserRow> {
        let id = u.get("id").and_then(|v| v.as_f64())? as i64;
        let source = u.get("source").and_then(|v| v.as_str()).unwrap_or("").to_string();
        Some(UserRow {
            id,
            username: u.get("username").and_then(|v| v.as_str()).unwrap_or("").into(),
            display_name: u.get("display_name").and_then(|v| v.as_str()).unwrap_or("").into(),
            email: u.get("email").and_then(|v| v.as_str()).unwrap_or("").into(),
            password_set: u.get("password_set").and_then(|v| v.as_bool()).unwrap_or(false),
            source: if USER_SOURCES.contains(&source.as_str()) { source } else { "local".into() },
            is_break_glass: u.get("is_break_glass").and_then(|v| v.as_bool()).unwrap_or(false),
            disabled_at: u.get("disabled_at").and_then(|v| v.as_str()).unwrap_or("").into(),
            created_at: u.get("created_at").and_then(|v| v.as_str()).unwrap_or("").into(),
            updated_at: u.get("updated_at").and_then(|v| v.as_str()).unwrap_or("").into(),
        })
    }

    pub fn task_from_doc(t: &J) -> Result<TaskRow, String> {
        Ok(TaskRow {
            id: t.get("id").and_then(|v| v.as_f64()).unwrap_or(0.0) as i64,
            name: t.get("name").and_then(|v| v.as_str()).unwrap_or("").into(),
            description: t.get("description").and_then(|v| v.as_str()).unwrap_or("").into(),
            goal: t.get("goal").and_then(|v| v.as_str()).unwrap_or("").into(),
            status: t.get("status").and_then(|v| v.as_str()).unwrap_or("created").into(),
            paused: t.get("paused").and_then(|v| v.as_bool()).unwrap_or(false),
            exploration_id: t.get("exploration_id").and_then(|v| v.as_f64()).unwrap_or(0.0) as i64,
            session_id: t.get("sessionID").and_then(|v| v.as_str()).unwrap_or("").into(),
            llm_profile_id: t.get("llm_profile_id").and_then(|v| v.as_str()).unwrap_or("").into(),
            created_at: t.get("created_at").and_then(|v| v.as_str()).unwrap_or("").into(),
            updated_at: t.get("updated_at").and_then(|v| v.as_str()).unwrap_or("").into(),
        })
    }
}


#[cfg(test)]
mod finding_store_tests {
    use super::*;

    #[test]
    fn finding_status_and_delete_update_the_listed_findings() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos() as i64;
        let task = 50_000_000_000 + (unique.rem_euclid(1_000_000_000));
        let store = Store::shared();
        let a = store
            .record_finding(task, None, "xss", "reflected-a", "high", "s", "proof-a", "test")
            .unwrap();
        let b = store
            .record_finding(task, None, "sqli", "login-b", "medium", "s", "proof-b", "test")
            .unwrap();

        assert_eq!(store.set_finding_status(task, a, "verified").unwrap(), 1);
        assert_eq!(store.get_finding(task, a).unwrap().unwrap().status, "verified");
        assert_eq!(store.set_finding_status(task, 999_999, "verified").unwrap(), 0);

        assert_eq!(store.delete_finding(task, a).unwrap(), 1);
        assert!(store.get_finding(task, a).unwrap().is_none());
        assert_eq!(store.list_findings(task).unwrap().len(), 1);

        let c = store
            .record_finding(task, None, "idor", "object-c", "high", "s", "proof-c", "test")
            .unwrap();
        assert_ne!(c, b, "deleting an earlier row must not reuse its numeric id");
        assert_eq!(store.delete_finding(task, c).unwrap(), 1);
        assert_eq!(store.delete_finding(task, b).unwrap(), 1);
    }
}
