//! Goals: the session's goal / intent / hint nodes (Roma: exploration_nodes,
//! ported onto the agent registry — session-keyed, process-local).
//!
//! Node kinds: `goal` (what the run should achieve), `intent` (one planned
//! step, with state `open` / `done` / `blocked`), `hint` (a steering note),
//! `fact` (a conclusion). Every row carries `kind`, `state`, `payload`,
//! `priority`, `source`, `at`.

use super::runinfo::{registry_get, registry_push, registry_retain, registry_set};
use crate::json::{self, J};

fn kind_rows(session: &str, kind: &str) -> Vec<J> {
    registry_get(session)
        .into_iter()
        .filter(|n| n.get("kind").and_then(|v| v.as_str()) == Some(kind))
        .collect()
}

/// AddGoal registers a goal node.
pub fn add_goal(session: &str, payload: &str, source: &str) -> usize {
    registry_push(session, node("goal", payload, 5, source))
}

/// AddIntent registers one planned step (`open` until a worker completes it).
pub fn add_intent(session: &str, payload: &str, priority: i64, source: &str) -> usize {
    let mut row = node("intent", payload, priority, source);
    row.set("state", json::s("open"));
    registry_push(session, row)
}

/// AddHint registers a steering note.
pub fn add_hint(session: &str, payload: &str, source: &str) -> usize {
    registry_push(session, node("hint", payload, 5, source))
}

/// AddFact records a conclusion (kind `fact`, state `confirmed`).
pub fn add_fact(session: &str, payload: &str, source: &str) -> usize {
    let mut row = node("fact", payload, 5, source);
    row.set("state", json::s("confirmed"));
    registry_push(session, row)
}

fn node(kind: &str, payload: &str, priority: i64, source: &str) -> J {
    json::o(vec![
        ("id", json::s(&format!("n{}", json::now_ms() as i64))),
        ("kind", json::s(kind)),
        ("state", json::s(if kind == "intent" { "open" } else { "set" })),
        ("payload", json::s(payload)),
        ("priority", json::n(priority as f64)),
        ("source", json::s(source)),
        ("at", json::n(json::now_ms())),
    ])
}

/// SetGoals replaces every goal node of the session (Roma set_goals).
pub fn set_goals(session: &str, goals: &[String], source: &str) -> Vec<usize> {
    let mut rows = registry_get(session);
    rows.retain(|n| n.get("kind").and_then(|v| v.as_str()) != Some("goal"));
    registry_set(session, rows);
    goals
        .iter()
        .filter(|g| !g.trim().is_empty())
        .map(|g| add_goal(session, g, source))
        .collect()
}

/// ClaimIntent flips one open intent to `running` (first match wins; the
/// in-process runner is single-threaded per session, so the claim is safe).
pub fn claim_intent(session: &str, intent_payload: &str) -> bool {
    let mut rows = registry_get(session);
    let mut claimed = false;
    for n in rows.iter_mut() {
        let is_open = n.get("kind").and_then(|v| v.as_str()) == Some("intent")
            && n.get("state").and_then(|v| v.as_str()) == Some("open")
            && n.get("payload").and_then(|v| v.as_str()) == Some(intent_payload);
        if is_open {
            n.set("state", json::s("running"));
            claimed = true;
            break;
        }
    }
    if claimed {
        registry_set(session, rows);
    }
    claimed
}

/// CompleteNode sets an intent's final state (`done` / `blocked`).
pub fn complete_node(session: &str, intent_payload: &str, state: &str) -> bool {
    let mut rows = registry_get(session);
    let mut done = false;
    for n in rows.iter_mut() {
        let is_it = n.get("kind").and_then(|v| v.as_str()) == Some("intent")
            && n.get("payload").and_then(|v| v.as_str()) == Some(intent_payload);
        if is_it {
            n.set("state", json::s(state));
            done = true;
        }
    }
    if done {
        registry_set(session, rows);
    }
    done
}

/// GoalState is the completion picture the planner round and the wrap-up use.
#[derive(Debug, Clone)]
pub struct GoalState {
    pub total: i64,
    pub done: i64,
    pub met: bool,
}

pub fn goal_state(session: &str) -> GoalState {
    let goals = kind_rows(session, "goal");
    let total = goals.len() as i64;
    let done = goals
        .iter()
        .filter(|g| g.get("state").and_then(|v| v.as_str()) == Some("done"))
        .count() as i64;
    GoalState {
        total,
        done,
        met: total > 0 && done >= total,
    }
}

/// MarkGoalDone completes one goal by substring match of its payload.
pub fn mark_goal_done(session: &str, needle: &str) -> usize {
    let mut rows = registry_get(session);
    let mut n = 0;
    for goal in rows.iter_mut() {
        let matches = goal.get("kind").and_then(|v| v.as_str()) == Some("goal")
            && goal
                .get("payload")
                .and_then(|v| v.as_str())
                .is_some_and(|p| p.to_lowercase().contains(&needle.to_lowercase()));
        if matches {
            goal.set("state", json::s("done"));
            n += 1;
        }
    }
    if n > 0 {
        registry_set(session, rows);
    }
    n
}

/// OpenIntents lists the still-open intents, lowest priority number first.
pub fn open_intents(session: &str, limit: usize) -> Vec<J> {
    let mut intents: Vec<J> = registry_get(session)
        .into_iter()
        .filter(|n| {
            n.get("kind").and_then(|v| v.as_str()) == Some("intent")
                && matches!(
                    n.get("state").and_then(|v| v.as_str()),
                    Some("open") | Some("running")
                )
        })
        .collect();
    intents.sort_by_key(|n| n.get("priority").and_then(|v| v.as_f64()).unwrap_or(5.0) as i64);
    intents.truncate(limit);
    intents
}

/// Clear drops every node of a session (used when a session is deleted).
pub fn clear(session: &str) {
    registry_retain(session, |_| false);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goals_roundtrip() {
        set_goals("gs", &["reach the root".to_string()], "human");
        let state = goal_state("gs");
        assert_eq!(state.total, 1);
        assert!(!state.met);
        assert_eq!(mark_goal_done("gs", "root"), 1);
        assert!(goal_state("gs").met);
        set_goals("gs", &[], "human");
    }
}
