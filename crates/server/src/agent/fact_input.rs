//! RecordFactInput: the batch fact shape the worker loop accepts
//! (Roma: agent/fact_input.go). A call carries exactly `{"facts": [...]}`;
//! each item is one complete conclusion. The contract checks live in code —
//! the tool result tells the caller what was stored and what failed.

use super::goals;
use super::runinfo::trunc;
use crate::json::{self, J};

/// The field description the tool schema carries (structure, not policy).
pub const RECORD_FACT_FACTS_DESCRIPTION: &str = "The facts to record, usually exactly one. Every item is a complete fact with its own summary. This is the only top-level property: never send summary, detail, evidence, confidence, source, intent_id or asset ids beside facts. Returned ids match item order; retry only failed indices.";

/// RecordFacts validates and stores one batch. Returns `(ids, errors)`:
/// ids match item order (`None` for failed items), errors list the failed
/// indices with the reason.
pub fn record_facts(
    session: &str,
    args: &J,
    default_intent: Option<&str>,
    worker: &str,
) -> (Vec<Option<usize>>, Vec<String>) {
    let mut ids: Vec<Option<usize>> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    let Some(items) = args.get("facts").and_then(|f| f.as_arr()) else {
        return (ids, vec!["record_fact expects exactly {\"facts\": [...]}".to_string()]);
    };
    for (i, item) in items.iter().enumerate() {
        let summary = item.get("summary").and_then(|v| v.as_str()).unwrap_or("");
        if summary.trim().is_empty() {
            errors.push(format!("fact {i}: summary is required"));
            ids.push(None);
            continue;
        }
        let mut text = summary.to_string();
        if let Some(detail) = item.get("detail").and_then(|v| v.as_str()) {
            if !detail.trim().is_empty() {
                text.push_str("\n");
                text.push_str(detail);
            }
        }
        if let Some(evidence) = item.get("evidence").and_then(|v| v.as_str()) {
            if !evidence.trim().is_empty() {
                text.push_str("\nevidence: ");
                text.push_str(evidence);
            }
        }
        let source = item
            .get("source")
            .and_then(|v| v.as_str())
            .unwrap_or(worker);
        let id = goals::add_fact(session, &trunc(&text, 2000), source);
        ids.push(Some(id));
        // assets and intent links ride on the same registry row via fact_assets
        if let Some(asset_ids) = item.get("asset_ids").and_then(|v| v.as_arr()) {
            super::fact_assets::attach(session, id, asset_ids);
        }
        if let Some(intent) = item.get("intent_id").and_then(|v| v.as_str()) {
            super::fact_assets::link_intent(session, id, intent);
        } else if let Some(intent) = default_intent {
            super::fact_assets::link_intent(session, id, intent);
        }
    }
    (ids, errors)
}

/// Renders the tool result for a batch: stored ids per item, failed indices last.
pub fn render_result(ids: &[Option<usize>], errors: &[String]) -> String {
    let mut lines: Vec<String> = ids
        .iter()
        .enumerate()
        .map(|(i, id)| match id {
            Some(id) => format!("fact {i}: recorded #{id}"),
            None => format!("fact {i}: failed"),
        })
        .collect();
    lines.extend(errors.iter().cloned());
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_contract() {
        let args = json::parse(r#"{"facts":[{"summary":"a"},{"detail":"no summary"}]}"#).unwrap();
        let (ids, errors) = record_facts("t-fact", &args, None, "worker");
        assert_eq!(ids.len(), 2);
        assert!(ids[0].is_some());
        assert!(ids[1].is_none());
        assert_eq!(errors.len(), 1);
        let args2 = json::parse(r#"{"summary":"wrong shape"}"#).unwrap();
        let (_, errors2) = record_facts("t-fact", &args2, None, "worker");
        assert!(!errors2.is_empty());
    }
}
