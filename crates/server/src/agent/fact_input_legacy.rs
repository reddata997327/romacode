//! Legacy fact shapes: the single-fact call and the "released" wording the
//! earlier engine protocol used, mapped onto the current batch contract
//! (Roma: agent/fact_input_legacy.go). Old callers keep working; the
//! descriptions are schema text only.

use super::fact_input;
use crate::json::{self, J};

/// The legacy single-fact description (schema text).
pub const RECORD_FACT_LEGACY_FACTS_DESCRIPTION: &str = "A non-empty batch of complete facts. Every item needs its own summary. Only intent_id inherits from the top level. Returned ids match item order; retry only failed indices.";

/// The released (multi-conclusion) description (schema text).
pub const RECORD_FACT_RELEASED_FACTS_DESCRIPTION: &str = "array of facts; element fields same as the top-level fields below (summary/detail/evidence/confidence/intent_id/asset_ids); omitting intent_id falls back to the top-level intent_id. The returned ids match this array in length and order.";

/// Accepts both shapes: a bare fact object, or `{facts: [...]}`. A bare
/// object is wrapped before the batch validator sees it.
pub fn record_any(
    session: &str,
    args: &J,
    default_intent: Option<&str>,
    worker: &str,
) -> (Vec<Option<usize>>, Vec<String>) {
    if args.get("facts").is_some() {
        return fact_input::record_facts(session, args, default_intent, worker);
    }
    if args.get("summary").is_some() {
        let wrapped = json::o(vec![("facts", J::Arr(vec![args.clone()]))]);
        return fact_input::record_facts(session, &wrapped, default_intent, worker);
    }
    (
        Vec::new(),
        vec!["record_fact expects {\"facts\": [...]} or a single fact object".to_string()],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_shapes_map_to_the_batch() {
        let bare = json::parse(r#"{"summary":"legacy shape"}"#).unwrap();
        let (ids, errors) = record_any("t-legacy", &bare, None, "worker");
        assert_eq!(ids.len(), 1);
        assert!(ids[0].is_some());
        assert!(errors.is_empty());
    }
}
