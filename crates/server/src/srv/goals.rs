//! Server-side goals bookkeeping (Roma: server/goals.rs): the queue of
//! tasks waiting for a concurrency slot and the goal-spec parsing the Roma
//! server used. The roma engine runs one task per session, so the queue is
//! a small registry with admit/revive helpers.

use romacode_server::json::{self, J};

/// goalSpec: a goal line with an optional finding class tag.
#[derive(Debug, Clone, Default)]
pub struct GoalSpec {
    pub text: String,
    pub vuln_class: String,
}

/// parse_goal_specs: "text | vulnclass" lines into specs.
pub fn parse_goal_specs(lines: &[String]) -> Vec<GoalSpec> {
    lines
        .iter()
        .map(|line| match line.rsplit_once('|') {
            Some((text, class)) if !class.trim().is_empty() => GoalSpec {
                text: text.trim().to_string(),
                vuln_class: class.trim().to_string(),
            },
            _ => GoalSpec {
                text: line.trim().to_string(),
                vuln_class: String::new(),
            },
        })
        .filter(|s| !s.text.is_empty())
        .collect()
}

/// The admit queue document (which tasks wait for a slot).
pub fn queue(session: &str) -> J {
    let rows = romacode_server::agent::runinfo::registry_get(&format!("{session}::queue"));
    json::o(vec![("items", romacode_server::json::J::Arr(rows))])
}

/// Admit one task id to the queue.
pub fn admit(session: &str, task_id: i64) -> usize {
    romacode_server::agent::runinfo::registry_push(
        &format!("{session}::queue"),
        json::o(vec![
            ("task_id", json::n(task_id as f64)),
            ("at", json::n(json::now_ms())),
        ]),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goal_specs_parse() {
        let specs = parse_goal_specs(&["find the admin panel | authz".to_string(), "enumerate hosts".to_string()]);
        assert_eq!(specs.len(), 2);
        assert_eq!(specs[0].vuln_class, "authz");
        assert_eq!(specs[1].vuln_class, "");
    }
}
