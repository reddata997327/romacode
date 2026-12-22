//! Knowledge search: keyword search over the run's own nodes (facts, hints,
//! findings, hypotheses). Simple scoring: one point per matched keyword, rows
//! ordered by score then recency. The roma SQL memory (`memory_recall`)
//! covers the project-wide layer; this one is run-local.

use super::finding_recorder::FindingRecorder;
use super::runinfo::{registry_get, trunc};
use crate::json::{self, J};

/// Search returns up to `limit` rows as rendered lines.
pub fn search(session: &str, query: &str, limit: usize) -> String {
    let keywords: Vec<String> = query
        .split_whitespace()
        .map(|k| k.to_lowercase())
        .filter(|k| !k.is_empty())
        .collect();
    if keywords.is_empty() {
        return "knowledge_search: no keywords".into();
    }
    let mut scored: Vec<(usize, String)> = Vec::new();

    for node in registry_get(session) {
        let payload = node.get("payload").and_then(|v| v.as_str()).unwrap_or("");
        let kind = node.get("kind").and_then(|v| v.as_str()).unwrap_or("node");
        let score = keywords
            .iter()
            .filter(|k| payload.to_lowercase().contains(k.as_str()))
            .count();
        if score > 0 {
            scored.push((
                score,
                format!("[{kind}] {}", trunc(payload, 200)),
            ));
        }
    }
    for finding in FindingRecorder::new(session).list() {
        let summary = finding.get("summary").and_then(|v| v.as_str()).unwrap_or("");
        let name = finding.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let sev = finding.get("severity").and_then(|v| v.as_str()).unwrap_or("");
        let text = format!("[{sev}] {name}: {summary}");
        let score = keywords
            .iter()
            .filter(|k| text.to_lowercase().contains(k.as_str()))
            .count();
        if score > 0 {
            scored.push((score, trunc(&text, 200)));
        }
    }
    for hyp in registry_get(&format!("{session}::hypotheses")) {
        let text = hyp.get("text").and_then(|v| v.as_str()).unwrap_or("");
        let state = hyp.get("state").and_then(|v| v.as_str()).unwrap_or("");
        let score = keywords
            .iter()
            .filter(|k| text.to_lowercase().contains(k.as_str()))
            .count();
        if score > 0 {
            scored.push((score, format!("[hypothesis/{state}] {}", trunc(text, 200))));
        }
    }

    scored.sort_by(|a, b| b.0.cmp(&a.0));
    let lines: Vec<String> = scored.into_iter().take(limit).map(|(_, l)| l).collect();
    if lines.is_empty() {
        format!("no knowledge rows match {query:?}")
    } else {
        lines.join("\n")
    }
}
