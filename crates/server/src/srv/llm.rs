//! The LLM view the engine layer serves (Roma: server/llmpool.rs, re-based
//! onto roma's provider stack — no parallel pool; the roma agent facade
//! resolves targets through `romacode_server::agent::provider`).

use super::Server;
use romacode_server::json::{self, J};

/// GET /api/llm/pool — the roma provider roster the engine runs on.
pub fn pool(_srv: &Server) -> J {
    let chain: Vec<J> = romacode_server::provider::SPECS
        .iter()
        .take(20)
        .map(|spec| {
            json::o(vec![
                ("id", json::s(spec.id)),
                ("name", json::s(spec.name)),
                ("kind", json::s(match spec.kind {
                    romacode_server::provider::Kind::OpenAi => "openai",
                    romacode_server::provider::Kind::Anthropic => "anthropic",
                    romacode_server::provider::Kind::Cloudflare => "cloudflare",
                })),
            ])
        })
        .collect();
    json::o(vec![("chain", J::Arr(chain)), ("total", json::n(romacode_server::provider::SPECS.len() as f64))])
}

/// GET /api/llm/health — a static snapshot (roma's provider has no circuit
/// breaker; the agent facade records per-call status instead).
pub fn health() -> J {
    json::o(vec![("mode", json::s("roma-provider")), ("trips", json::n(0.0))])
}

/// GET /api/llm/refusal — the server-side refusal policy and what it decided
/// so far (the verdict ledger). The server decides refusals itself; this is
/// its view of that behaviour.
pub fn refusal() -> J {
    romacode_server::refusal::snapshot()
}

/// POST /api/llm/refusal — applies a runtime policy update (`mode`, `action`,
/// `attempts`, `deny`) and returns the policy now in force.
pub fn set_refusal(body: &J) -> Result<J, J> {
    romacode_server::refusal::set_policy(body);
    Ok(romacode_server::refusal::policy_view())
}
