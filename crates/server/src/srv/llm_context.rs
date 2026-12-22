//! LLM context (Roma: server/llm_context.rs): the context document one
//! engine task keeps about its model usage — the engine store's call
//! records summarized for the run's session.

use super::store::Store;
use romacode_server::json::{self, J};

pub fn summary(task_key: &str) -> J {
    let store = Store::shared();
    let records = store.list_llm_records(200).unwrap_or_default();
    let mine: Vec<&super::store::LlmRecordRow> = records
        .iter()
        .filter(|r| r.session_id == task_key || r.task_id == task_key)
        .collect();
    let input: i64 = mine.iter().map(|r| r.input_tokens).sum();
    let output: i64 = mine.iter().map(|r| r.output_tokens).sum();
    let models: Vec<String> = {
        let mut m: Vec<String> = mine.iter().map(|r| r.model.clone()).collect();
        m.sort();
        m.dedup();
        m
    };
    json::o(vec![
        ("calls", json::n(mine.len() as f64)),
        ("input_tokens", json::n(input as f64)),
        ("output_tokens", json::n(output as f64)),
        ("models", json::J::Arr(models.into_iter().map(|m| json::s(&m)).collect())),
    ])
}
