//! Agent triggers: scheduled / event-driven agent runs (Roma:
//! server/triggers.rs, read + update over the registry-backed store).

use super::Server;
use romacode_server::agent::runinfo::{registry_get, registry_push, registry_set};
use romacode_server::json::{self, J};

fn slot() -> &'static str {
    "engine::triggers"
}

/// GET /api/triggers
pub fn list(_srv: &Server) -> J {
    let rows = registry_get(slot());
    json::o(vec![("items", J::Arr(rows))])
}

/// POST /api/triggers  {agent_key, kind, message}
pub fn add(srv: &Server, req: &J) -> Result<J, romacode_server::json::J> {
    let agent_key = req.get("agent_key").and_then(|v| v.as_str()).unwrap_or("mainagent");
    let kind = req.get("kind").and_then(|v| v.as_str()).unwrap_or("interval");
    let message = req.get("message").and_then(|v| v.as_str()).unwrap_or("");
    if message.trim().is_empty() {
        return Err(super::dto::err_doc(400, "message is required"));
    }
    let id = registry_push(
        slot(),
        json::o(vec![
            ("agent_key", json::s(agent_key)),
            ("kind", json::s(kind)),
            ("message", json::s(message)),
            ("enabled", json::b(true)),
        ]),
    );
    srv.manager.logs.info(&format!("trigger {id} registered ({kind})"));
    Ok(json::o(vec![("id", json::n(id as f64)), ("status", json::s("registered"))]))
}

/// PATCH /api/triggers/{id}  {enabled}
pub fn set_enabled(id: f64, enabled: bool) -> Result<J, romacode_server::json::J> {
    let rows = registry_get(slot());
    let mut n = 0;
    let mut out: Vec<J> = Vec::new();
    for r in rows {
        let mut r = r;
        if r.get("id").and_then(|v| v.as_f64()) == Some(id) {
            r.set("enabled", json::b(enabled));
            n += 1;
        }
        out.push(r);
    }
    registry_set(slot(), out);
    if n == 0 {
        Err(super::dto::err_doc(404, "trigger not found"))
    } else {
        Ok(json::o(vec![("id", json::n(id)), ("enabled", json::b(enabled))]))
    }
}
