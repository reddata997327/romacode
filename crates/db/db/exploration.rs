// Ported from `db/exploration.go` (the Go task/exploration store lives across
// exploration.go + exploration_nodes helpers; the port concentrates the task
// + node CRUD used by the live engine here).
// STATUS: real implementation.
//! Tasks, explorations and exploration nodes (goals / intents / facts).

use crate::db::constants as c;
use crate::db::db::Store;
use crate::db::store::{Node, Task};
use crate::db::util::{now_iso, query_i64};
use rusqlite::{OptionalExtension, Row};

fn task_from_row(r: &Row) -> rusqlite::Result<Task> {
    Ok(Task {
        id: r.get("id")?,
        name: r.get("name")?,
        description: r.get("description")?,
        goal: r.get("goal")?,
        exploration_id: r.get("exploration_id")?,
        status: r.get("status")?,
        paused: r.get::<_, i64>("paused")? != 0,
        queued: r.get::<_, i64>("queued")? != 0,
        llm_profile_id: r.get("llm_profile_id")?,
        created_at: r.get::<_, Option<String>>("created_at")?.unwrap_or_default(),
        updated_at: r.get::<_, Option<String>>("updated_at")?.unwrap_or_default(),
    })
}

const TASK_COLS: &str = "id, name, description, goal, exploration_id, status, paused, queued, llm_profile_id, created_at, updated_at";

impl Store {
    /// CreateTask inserts the task, its exploration, and the origin fact node
    /// (Go: db.CreateTask + seed origin fact).
    pub fn create_task(&self, name: &str, description: &str, goal: &str) -> crate::Result<Task> {
        let now = now_iso();
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO explorations (goal, status) VALUES (?1, 'open')",
                rusqlite::params![goal],
            )?;
            let expl = conn.last_insert_rowid();
            conn.execute(
                "INSERT INTO tasks (name, description, goal, exploration_id, status, paused, queued, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, 'created', 0, 0, ?5, ?5)",
                rusqlite::params![name, description, goal, expl, now],
            )?;
            let id = conn.last_insert_rowid();
            conn.execute(
                "INSERT INTO exploration_nodes (exploration_id, kind, payload, priority, state, origin, owner, created_at, updated_at)
                 VALUES (?1, 'fact', ?2, 0, 'origin', 'system', 'system', ?3, ?3)",
                rusqlite::params![expl, format!("task created: {name} - goal: {goal}"), now],
            )?;
            let mut stmt = conn.prepare(&format!("SELECT {TASK_COLS} FROM tasks WHERE id = ?1"))?;
            stmt.query_row(rusqlite::params![id], task_from_row)
                .map_err(|e| e.into())
        })
    }

    pub fn get_task(&self, id: i64) -> crate::Result<Option<Task>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(&format!("SELECT {TASK_COLS} FROM tasks WHERE id = ?1"))?;
            let t = stmt
                .query_row(rusqlite::params![id], task_from_row)
                .optional()?
                .map(|t| t);
            Ok(t)
        })
    }

    pub fn list_tasks(&self, limit: i64) -> crate::Result<Vec<Task>> {
        self.with_conn(|conn| {
            let mut stmt =
                conn.prepare(&format!("SELECT {TASK_COLS} FROM tasks ORDER BY id DESC LIMIT ?1"))?;
            let rows = stmt.query_map(rusqlite::params![limit], task_from_row)?;
            Ok(rows.filter_map(|r| r.ok()).collect())
        })
    }

    /// SetTaskStatus updates status (+ paused flag); returns rows affected.
    pub fn set_task_status(&self, id: i64, status: &str) -> crate::Result<usize> {
        if !c::TASK_STATUSES.contains(&status) {
            return Err(crate::RomaError(format!("invalid task status {status:?}")));
        }
        let now = now_iso();
        self.exec(
            "UPDATE tasks SET status = ?2, paused = ?3, updated_at = ?4 WHERE id = ?1",
            &[&id, &status, &(status == c::TASK_PAUSED) as &dyn rusqlite::ToSql, &now],
        )
    }

    pub fn set_task_llm_profile(&self, id: i64, profile_id: Option<i64>) -> crate::Result<usize> {
        self.exec(
            "UPDATE tasks SET llm_profile_id = ?2, updated_at = ?3 WHERE id = ?1",
            &[&id, &profile_id, &now_iso()],
        )
    }

    pub fn delete_task(&self, id: i64) -> crate::Result<usize> {
        self.exec("DELETE FROM tasks WHERE id = ?1", &[&id])
    }

    /// AddGoal appends a goal node to the exploration (agent set_goals).
    pub fn add_goal(&self, exploration_id: i64, goal: &str, origin: &str) -> crate::Result<i64> {
        self.add_node(exploration_id, c::KIND_GOAL, goal, 0, c::STATE_NEW, origin, "mainagent")
    }

    /// AddHint appends a strategic hint node (main agent add_hint).
    pub fn add_hint(&self, exploration_id: i64, hint: &str, origin: &str) -> crate::Result<i64> {
        self.add_node(exploration_id, c::KIND_HINT, hint, 0, c::STATE_NEW, origin, "mainagent")
    }

    /// AddIntent appends an intent node (planner output).
    pub fn add_intent(
        &self,
        exploration_id: i64,
        intent: &str,
        priority: i64,
        origin: &str,
    ) -> crate::Result<i64> {
        self.add_node(exploration_id, c::KIND_INTENT, intent, priority, c::STATE_NEW, origin, "planner")
    }

    /// AddFact appends a fact node (worker conclusion).
    pub fn add_fact(
        &self,
        exploration_id: i64,
        fact: &str,
        owner: &str,
        state: &str,
    ) -> crate::Result<i64> {
        self.add_node(exploration_id, c::KIND_FACT, fact, 0, state, "worker", owner)
    }

    pub fn add_node(
        &self,
        exploration_id: i64,
        kind: &str,
        payload: &str,
        priority: i64,
        state: &str,
        origin: &str,
        owner: &str,
    ) -> crate::Result<i64> {
        let now = now_iso();
        self.exec(
            "INSERT INTO exploration_nodes (exploration_id, kind, payload, priority, state, origin, owner, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8)",
            &[&exploration_id, &kind, &payload, &priority, &state, &origin, &owner, &now],
        )?;
        self.last_id()
    }

    fn node_from_row(r: &Row) -> rusqlite::Result<Node> {
        Ok(Node {
            id: r.get("id")?,
            exploration_id: r.get("exploration_id")?,
            kind: r.get("kind")?,
            payload: r.get("payload")?,
            priority: r.get("priority")?,
            state: r.get("state")?,
            origin: r.get("origin")?,
            owner: r.get("owner")?,
            created_at: r.get::<_, Option<String>>("created_at")?.unwrap_or_default(),
            updated_at: r.get::<_, Option<String>>("updated_at")?.unwrap_or_default(),
        })
    }

    /// OpenIntents returns the planner frontier, highest priority first.
    pub fn open_intents(&self, exploration_id: i64, limit: i64) -> crate::Result<Vec<Node>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, exploration_id, kind, payload, priority, state, origin, owner, created_at, updated_at
                 FROM exploration_nodes
                 WHERE exploration_id = ?1 AND kind = 'intent' AND state IN ('new','blocked')
                 ORDER BY priority DESC, id ASC LIMIT ?2",
            )?;
            let rows = stmt.query_map(rusqlite::params![exploration_id, limit], Self::node_from_row)?;
            Ok(rows.filter_map(|r| r.ok()).collect())
        })
    }

    /// ClaimIntent atomically flips one open intent to running (worker pickup).
    pub fn claim_intent(&self, exploration_id: i64, node_id: i64) -> crate::Result<bool> {
        let n = self.exec(
            "UPDATE exploration_nodes SET state = 'running', updated_at = ?3
             WHERE id = ?2 AND exploration_id = ?1 AND state = 'new'",
            &[&exploration_id, &node_id, &now_iso()],
        )?;
        Ok(n > 0)
    }

    pub fn complete_node(&self, node_id: i64, state: &str) -> crate::Result<usize> {
        self.exec(
            "UPDATE exploration_nodes SET state = ?2, updated_at = ?3 WHERE id = ?1",
            &[&node_id, &state, &now_iso()],
        )
    }

    pub fn list_nodes(&self, exploration_id: i64, kinds: &[&str], limit: i64) -> crate::Result<Vec<Node>> {
        // kinds are internal constants (never user input) - inlined into SQL
        let kinds_sql = kinds
            .iter()
            .map(|k| format!("'{}'", k.replace('\'', "")))
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "SELECT id, exploration_id, kind, payload, priority, state, origin, owner, created_at, updated_at
             FROM exploration_nodes WHERE exploration_id = ?1 AND kind IN ({kinds_sql})
             ORDER BY id ASC LIMIT {limit}"
        );
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(rusqlite::params![exploration_id], Self::node_from_row)?;
            Ok(rows.filter_map(|r| r.ok()).collect())
        })
    }

    /// GraphOverview is the compact state the main agent + reports read.
    pub fn graph_overview(&self, exploration_id: i64) -> crate::Result<serde_json::Value> {
        let goals: Vec<String> = self.list_nodes(exploration_id, &[c::KIND_GOAL], 100)?
            .iter().map(|n| n.payload.clone()).collect();
        let intents: Vec<serde_json::Value> = self.list_nodes(exploration_id, &[c::KIND_INTENT], 200)?
            .iter().map(|n| serde_json::json!({"id": n.id, "state": n.state, "priority": n.priority, "payload": n.payload})).collect();
        let facts: Vec<String> = self.list_nodes(exploration_id, &[c::KIND_FACT], 200)?
            .iter().map(|n| n.payload.clone()).collect();
        let open = query_i64(self,
            "SELECT count(*) FROM exploration_nodes WHERE exploration_id=?1 AND kind='intent' AND state='new'",
            &[&exploration_id])?;
        let running = query_i64(self,
            "SELECT count(*) FROM exploration_nodes WHERE exploration_id=?1 AND kind='intent' AND state='running'",
            &[&exploration_id])?;
        Ok(serde_json::json!({
            "goals": goals,
            "intents": intents,
            "facts": facts,
            "open_intents": open,
            "running_intents": running,
        }))
    }

    /// GoalsMet reports whether every goal node is marked done (planner loop
    /// termination condition).
    pub fn goals_met(&self, exploration_id: i64) -> crate::Result<bool> {
        let total = query_i64(self,
            "SELECT count(*) FROM exploration_nodes WHERE exploration_id=?1 AND kind='goal'",
            &[&exploration_id])?;
        if total == 0 { return Ok(false); }
        let done = query_i64(self,
            "SELECT count(*) FROM exploration_nodes WHERE exploration_id=?1 AND kind='goal' AND state='done'",
            &[&exploration_id])?;
        Ok(done >= total)
    }

    /// SetExplorationStatus updates the exploration (open/achieved/failed).
    pub fn set_exploration_status(&self, exploration_id: i64, status: &str) -> crate::Result<usize> {
        if !matches!(status, c::EXPL_OPEN | c::EXPL_ACHIEVED | c::EXPL_FAILED) {
            return Err(crate::RomaError(format!("invalid exploration status {status:?}")));
        }
        self.exec(
            "UPDATE explorations SET status = ?2, updated_at = ?3 WHERE id = ?1",
            &[&exploration_id, &status, &now_iso()],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn task_lifecycle() {
        let s = crate::db::db::Store::open_in_memory().unwrap();
        let t = s.create_task("probe", "d", "check the banner").unwrap();
        assert_eq!(t.status, c::TASK_CREATED);
        assert!(t.exploration_id > 0);
        s.set_task_status(t.id, c::TASK_RUNNING).unwrap();
        let g = s.get_task(t.id).unwrap().unwrap();
        assert_eq!(g.status, c::TASK_RUNNING);
        let i1 = s.add_intent(t.exploration_id, "fetch banner", 5, "planner").unwrap();
        let i2 = s.add_intent(t.exploration_id, "fetch headers", 7, "planner").unwrap();
        let open = s.open_intents(t.exploration_id, 10).unwrap();
        assert_eq!(open.len(), 2);
        assert_eq!(open[0].id, i2, "priority 7 first");
        assert!(s.claim_intent(t.exploration_id, i1).unwrap());
        assert!(!s.claim_intent(t.exploration_id, i1).unwrap(), "already claimed");
        s.add_goal(t.exploration_id, "banner captured", "human").unwrap();
        assert!(!s.goals_met(t.exploration_id).unwrap());
        let ov = s.graph_overview(t.exploration_id).unwrap();
        assert_eq!(ov["open_intents"], 1);
        s.delete_task(t.id).unwrap();
        assert!(s.get_task(t.id).unwrap().is_none());
    }
}
