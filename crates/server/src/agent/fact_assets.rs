//! FactAssets: links between a fact row and the assets / intent it belongs to
//! (Roma: agent/fact_assets.go). The links ride in the `<session>::fact_links`
//! registry slot as `{fact_id, asset_ids, intent_id}` rows.

use super::runinfo::{registry_get, registry_push, registry_set};
use crate::json::{self, J};

fn slot(session: &str) -> String {
    format!("{session}::fact_links")
}

/// Attach asset ids to a fact.
pub fn attach(session: &str, fact_id: usize, asset_ids: &[J]) {
    let names: Vec<J> = asset_ids
        .iter()
        .filter_map(|a| a.as_str().map(json::s))
        .collect();
    registry_push(
        &slot(session),
        json::o(vec![
            ("fact_id", json::n(fact_id as f64)),
            ("asset_ids", J::Arr(names)),
            ("intent_id", J::Null),
        ]),
    );
}

/// Link a fact to the intent it was recorded under.
pub fn link_intent(session: &str, fact_id: usize, intent_id: &str) {
    registry_push(
        &slot(session),
        json::o(vec![
            ("fact_id", json::n(fact_id as f64)),
            ("asset_ids", J::Arr(vec![])),
            ("intent_id", json::s(intent_id)),
        ]),
    );
}

/// The links recorded for one fact.
pub fn links_of(session: &str, fact_id: usize) -> Vec<J> {
    registry_get(&slot(session))
        .into_iter()
        .filter(|l| l.get("fact_id").and_then(|v| v.as_f64()) == Some(fact_id as f64))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_recorded_per_fact() {
        attach(
            "t-assets",
            1,
            &[json::s("asset-1"), json::n(2.0)],
        );
        link_intent("t-assets", 1, "i9");
        let links = links_of("t-assets", 1);
        assert_eq!(links.len(), 2);
        assert_eq!(
            links[0].get("asset_ids").unwrap().as_arr().unwrap().len(),
            1 // the numeric asset id is dropped, only names attach
        );
    }
}
