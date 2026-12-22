//! bbot ingest: read a bbot event JSONL file and turn the notable events into
//! facts (Roma: agent/bbot_ingest.go). Events with `type` in the notable set
//! (TECHNOLOGY, VULNERABILITY, FINDING, URL) become one fact each, capped.

use super::filetools;
use super::runinfo::trunc;
use crate::json::{self, J};

pub const BBOT_NOTABLE_MAX: usize = 20;

const NOTABLE_TYPES: [&str; 4] = ["TECHNOLOGY", "VULNERABILITY", "FINDING", "URL_OPEN"];

/// Ingest one bbot JSONL file; returns the tool-result summary.
pub fn ingest(session: &str, path: &std::path::Path) -> Result<String, String> {
    let text = filetools::read(path)?;
    let mut lines = Vec::new();
    let mut total = 0usize;
    for row in text.lines().take(super::scan_ingest::SCAN_MAX_ITEMS) {
        let Ok(event) = json::parse(row.trim()) else { continue };
        total += 1;
        let kind = event.get("type").and_then(|v| v.as_str()).unwrap_or("");
        if !NOTABLE_TYPES.contains(&kind) {
            continue;
        }
        if lines.len() >= BBOT_NOTABLE_MAX {
            continue;
        }
        let pretty = json::to_string(&event);
        let id = super::goals::add_fact(session, &trunc(&pretty, 500), "bbot");
        lines.push(format!("{kind} event → fact #{id}: {pretty}"));
    }
    Ok(format!(
        "ingested {} : {total} events, {} notable\n{}",
        path.display(),
        lines.len(),
        lines.join("\n")
    ))
}
