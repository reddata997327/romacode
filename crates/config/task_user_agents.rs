// Ported from `config/task_user_agents.go` (141 Go LOC).
// STATUS: real implementation.
//! Task user-agent pools: per-origin rotation of User-Agent strings.

use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct TaskUserAgents {
    /// origin -> user-agent list (Go: map[string][]string)
    pub by_origin: HashMap<String, Vec<String>>,
}

/// DefaultUserAgent used when no pool matches the origin.
pub const DEFAULT_USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36";

impl TaskUserAgents {
    /// Parse from the JSON config shape (Go: TaskUserAgents.UnmarshalJSON).
    pub fn parse(v: &serde_json::Value) -> Self {
        let mut by_origin = HashMap::new();
        if let Some(map) = v.as_object() {
            for (k, val) in map {
                if let Some(arr) = val.as_array() {
                    let uas: Vec<String> = arr
                        .iter()
                        .filter_map(|x| x.as_str().map(|s| s.to_string()))
                        .collect();
                    if !uas.is_empty() {
                        by_origin.insert(k.clone(), uas);
                    }
                }
            }
        }
        Self { by_origin }
    }

    /// For returns the user-agent list for an origin (host[:port]).
    pub fn for_origin(&self, origin: &str) -> Vec<String> {
        let key = origin.trim().trim_end_matches('/').to_lowercase();
        if let Some(v) = self.by_origin.get(&key) {
            return v.clone();
        }
        Vec::new()
    }

    /// Pick rotates through the pool for an origin (index = counter).
    pub fn pick(&self, origin: &str, counter: usize) -> String {
        let pool = self.for_origin(origin);
        if pool.is_empty() {
            return DEFAULT_USER_AGENT.to_string();
        }
        pool[counter % pool.len()].clone()
    }

    pub fn is_empty(&self) -> bool {
        self.by_origin.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_and_pick() {
        let v: serde_json::Value = serde_json::json!({
            "app.example.com": ["UA/1", "UA/2"]
        });
        let t = TaskUserAgents::parse(&v);
        assert_eq!(t.pick("app.example.com", 0), "UA/1");
        assert_eq!(t.pick("app.example.com", 2), "UA/1");
        assert_eq!(t.pick("other.example.com", 0), DEFAULT_USER_AGENT);
    }
}
