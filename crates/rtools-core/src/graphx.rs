//! graphx — query/analysis engine over merged engagement graphs (JSON files
//! produced by `rtools ingest`): filters, subgraph extraction, path finding,
//! centrality, diff, merge. CAT 22 backbone.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

#[derive(Debug, Default, Clone)]
pub struct Graph {
    pub nodes: BTreeMap<String, serde_json::Value>,
    pub edges: Vec<(String, String, String)>, // from, to, kind
    pub findings: BTreeMap<String, serde_json::Value>,
}

impl Graph {
    pub fn from_json(v: &serde_json::Value) -> Graph {
        let mut g = Graph::default();
        if let Some(nodes) = v.get("nodes").and_then(|n| n.as_array()) {
            for n in nodes {
                if let Some(id) = n.get("id").and_then(|i| i.as_str()) {
                    g.nodes.insert(id.to_string(), n.clone());
                }
            }
        }
        if let Some(edges) = v.get("edges").and_then(|e| e.as_array()) {
            for e in edges {
                let from = e.get("from").and_then(|x| x.as_str()).unwrap_or("");
                let to = e.get("to").and_then(|x| x.as_str()).unwrap_or("");
                let kind = e.get("kind").and_then(|x| x.as_str()).unwrap_or("");
                if !from.is_empty() && !to.is_empty() {
                    g.edges.push((from.to_string(), to.to_string(), kind.to_string()));
                }
            }
        }
        if let Some(fs) = v.get("findings").and_then(|f| f.as_array()) {
            for f in fs {
                if let Some(id) = f.get("id").and_then(|i| i.as_str()) {
                    g.findings.insert(id.to_string(), f.clone());
                }
            }
        }
        g
    }

    pub fn load(path: &str) -> Result<Graph, String> {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let v: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        Ok(Graph::from_json(&v))
    }

    /// Nodes matching an optional kind filter.
    pub fn nodes_of_kind(&self, kind: &str) -> Vec<(String, serde_json::Value)> {
        self.nodes.iter()
            .filter(|(_, v)| kind.is_empty() || v.get("kind").and_then(|k| k.as_str()) == Some(kind))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }

    /// BFS from a node up to max_hops; returns the induced subgraph node set.
    pub fn neighborhood(&self, start: &str, max_hops: usize, dir: u8) -> BTreeSet<String> {
        let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();
        for (f, t, _) in &self.edges {
            if dir != 2 { adj.entry(f).or_default().push(t); }
            if dir != 1 { adj.entry(t).or_default().push(f); }
        }
        let mut seen: BTreeSet<String> = BTreeSet::new();
        let mut q: VecDeque<(String, usize)> = VecDeque::new();
        q.push_back((start.to_string(), 0));
        seen.insert(start.to_string());
        while let Some((n, d)) = q.pop_front() {
            if d >= max_hops { continue; }
            if let Some(nb) = adj.get(n.as_str()) {
                for &x in nb {
                    if seen.insert(x.to_string()) {
                        q.push_back((x.to_string(), d + 1));
                    }
                }
            }
        }
        seen
    }

    /// All simple paths from `from` to `to` up to max_hops (capped count).
    pub fn paths(&self, from: &str, to: &str, max_hops: usize, cap: usize) -> Vec<Vec<String>> {
        let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();
        for (f, t, _) in &self.edges {
            adj.entry(f).or_default().push(t);
        }
        let mut out = Vec::new();
        let mut stack = vec![from.to_string()];
        let mut onpath: BTreeSet<String> = BTreeSet::from([from.to_string()]);
        dfs(from, to, &adj, max_hops, &mut stack, &mut onpath, &mut out, cap);
        out
    }

    /// Degree centrality (in+out) per node id.
    pub fn centrality(&self) -> Vec<(String, usize)> {
        let mut deg: BTreeMap<String, usize> = BTreeMap::new();
        for (f, t, _) in &self.edges {
            *deg.entry(f.clone()).or_default() += 1;
            *deg.entry(t.clone()).or_default() += 1;
        }
        let mut v: Vec<(String, usize)> = deg.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v
    }

    /// Diff two graphs: (added_nodes, removed_nodes, added_edges, removed_edges).
    pub fn diff(&self, other: &Graph) -> (Vec<String>, Vec<String>, Vec<String>, Vec<String>) {
        let an: BTreeSet<String> = self.nodes.keys().cloned().collect();
        let bn: BTreeSet<String> = other.nodes.keys().cloned().collect();
        let ae: BTreeSet<(String, String, String)> = self.edges.iter().cloned().collect();
        let be: BTreeSet<(String, String, String)> = other.edges.iter().cloned().collect();
        let added_n: Vec<String> = bn.difference(&an).cloned().collect();
        let removed_n: Vec<String> = an.difference(&bn).cloned().collect();
        let added_e: Vec<String> = be.difference(&ae).map(|(f, t, k)| format!("{k} {f} -> {t}")).collect();
        let removed_e: Vec<String> = ae.difference(&be).map(|(f, t, k)| format!("{k} {f} -> {t}")).collect();
        (added_n, removed_n, added_e, removed_e)
    }
}

fn dfs(
    cur: &str,
    to: &str,
    adj: &HashMap<&str, Vec<&str>>,
    budget: usize,
    stack: &mut Vec<String>,
    onpath: &mut BTreeSet<String>,
    out: &mut Vec<Vec<String>>,
    cap: usize,
) {
    if out.len() >= cap { return; }
    if cur == to {
        out.push(stack.clone());
        return;
    }
    if stack.len() > budget { return; }
    if let Some(nb) = adj.get(cur) {
        for &x in nb {
            if onpath.insert(x.to_string()) {
                stack.push(x.to_string());
                dfs(x, to, adj, budget, stack, onpath, out, cap);
                stack.pop();
                onpath.remove(x);
            }
        }
    }
}

/// Load a graph or return an empty one with an error recorded (tools keep going).
pub fn load_or_empty(path: &str) -> (Graph, Option<String>) {
    match Graph::load(path) {
        Ok(g) => (g, None),
        Err(e) => (Graph::default(), Some(e)),
    }
}

/// Severity ordering helper for reports.
pub fn severity_rank(s: &str) -> u8 {
    match s.to_lowercase().as_str() {
        "critical" => 5,
        "high" => 4,
        "medium" | "moderate" => 3,
        "low" => 2,
        _ => 1,
    }
}
