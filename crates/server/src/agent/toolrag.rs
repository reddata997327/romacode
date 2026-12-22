//! ToolRAG: rank the engine tool catalog against the current intent so a
//! runner can carry the most relevant subset in its prompt
//! (Roma: agent/toolrag.go; default top-k 12, only active from 20 tools).

use super::tools::ToolSet;

pub const TOOL_RAG_DEFAULT_K: usize = 12;
pub const TOOL_RAG_MIN_CATALOG: usize = 20;

/// Ranked tool names for one intent: keyword overlap between the intent text
/// and the tool's name + description, ties broken by catalog order.
pub fn rank(session: &str, intent: &str, k: usize) -> Vec<String> {
    let catalog = ToolSet::catalog();
    if intent.trim().is_empty() {
        return catalog.iter().take(k.max(1)).map(|t| t.name.to_string()).collect();
    }
    let keywords: Vec<String> = intent
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.len() > 2)
        .map(String::from)
        .collect();
    let _ = session; // reserved for per-run usage statistics
    let mut scored: Vec<(usize, usize, String)> = catalog
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let hay = format!("{} {}", t.name, t.description).to_lowercase();
            let score = keywords
                .iter()
                .filter(|kw| hay.contains(kw.as_str()))
                .count();
            (score, i, t.name.to_string())
        })
        .collect();
    // stable order: score desc, then catalog order
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut ranked: Vec<String> = scored.iter().filter(|(score, _, _)| *score > 0)
        .take(k.max(1)).map(|(_, _, n)| n.clone()).collect();
    // Fill remaining slots deterministically only when fewer than k tools matched.
    for (_, _, name) in &scored {
        if ranked.len() >= k.max(1) { break; }
        if !ranked.contains(name) { ranked.push(name.clone()); }
    }
    ranked
}

/// The default-k convenience wrapper.
pub fn top(session: &str, intent: &str) -> Vec<String> {
    rank(session, intent, TOOL_RAG_DEFAULT_K)
}
