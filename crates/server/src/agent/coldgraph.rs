//! Coldgraph: the run-state overview assembled from the registries — the
//! grounding block the main agent and the planner see, plus a union-find
//! grouping of intents by shared keyword (Roma: agent/coldgraph.go).

use super::goals;
use super::runinfo::registry_get;
use crate::json::{self, J};

/// Overview builds the graph document: goal state, open intents, counts.
pub fn overview(session: &str) -> J {
    let state = goals::goal_state(session);
    let open: Vec<J> = goals::open_intents(session, 25);
    let facts: Vec<J> = registry_get(session)
        .into_iter()
        .filter(|n| n.get("kind").and_then(|v| v.as_str()) == Some("fact"))
        .collect();
    let findings = super::finding_recorder::FindingRecorder::new(session).list();
    json::o(vec![
        ("goals", json::o(vec![
            ("total", json::n(state.total as f64)),
            ("done", json::n(state.done as f64)),
            ("met", json::b(state.met)),
        ])),
        ("open_intents", json::n(open.len() as f64)),
        ("intents", J::Arr(
            open.iter()
                .filter_map(|i| i.get("payload").and_then(|v| v.as_str()).map(json::s))
                .collect(),
        )),
        ("facts", json::n(facts.len() as f64)),
        ("findings", json::n(findings.len() as f64)),
        ("groups", J::Arr(groups(session).into_iter().map(|g| json::a(g.into_iter().map(json::s).collect())).collect())),
    ])
}

/// Union-find grouping: intents that share at least one keyword land in the
/// same group (the cold-start picture of what belongs together).
pub fn groups(session: &str) -> Vec<Vec<String>> {
    let intents: Vec<String> = goals::open_intents(session, 200)
        .iter()
        .filter_map(|i| i.get("payload").and_then(|v| v.as_str()).map(String::from))
        .collect();
    let n = intents.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(parent: &mut Vec<usize>, mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    let keywords = |s: &str| -> Vec<String> {
        s.to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|k| k.len() > 3)
            .map(String::from)
            .collect()
    };
    for i in 0..n {
        for j in (i + 1)..n {
            let a = keywords(&intents[i]);
            let b = keywords(&intents[j]);
            if a.iter().any(|k| b.contains(k)) {
                let (ri, rj) = (find(&mut parent, i), find(&mut parent, j));
                if ri != rj {
                    parent[ri] = rj;
                }
            }
        }
    }
    // grouping pass (root index -> members)
    let mut groups: Vec<Vec<String>> = Vec::new();
    let mut roots: Vec<usize> = Vec::new();
    for i in 0..n {
        let r = find(&mut parent, i);
        match roots.iter().position(|x| *x == r) {
            Some(g) => groups[g].push(intents[i].clone()),
            None => {
                roots.push(r);
                groups.push(vec![intents[i].clone()]);
            }
        }
    }
    groups
}
