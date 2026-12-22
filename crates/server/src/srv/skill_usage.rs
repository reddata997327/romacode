//! Skill usage (Roma: server/skill_usage.rs): which skills a session
//! loaded (the deferred queue's skill rows), plus the use counter.

use romacode_server::agent::runinfo::{registry_get, registry_push};
use romacode_server::json::{self, J};

pub fn record_use(session: &str, skill: &str) -> usize {
    registry_push(
        &format!("{session}::skill_usage"),
        json::o(vec![("skill", json::s(skill)), ("at", json::n(json::now_ms()))]),
    )
}

pub fn list(session: &str) -> Vec<J> {
    registry_get(&format!("{session}::skill_usage"))
}
