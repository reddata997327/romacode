//! Task control, metadata and LLM endpoints (Roma: server/task_control.rs +
//! task_metadata.rs + task_llm.rs, merged as one module set over `&Server`).

use super::dto;
use super::Server;
use romacode_server::json::{self, J};

/// POST /api/tasks/{id}/control  {action}
pub fn control(srv: &Server, id: i64, req: &J) -> Result<J, J> {
    let action = dto::parse_control(req).map_err(|e| dto::err_doc(400, &e))?;
    let task = srv
        .manager
        .store()
        .get_task(id)
        .map_err(dto::internal)?
        .ok_or_else(|| dto::err_doc(404, "task not found"))?;
    let new_status = match action.as_str() {
        "pause" => "paused",
        "resume" | "run" | "start" => "running",
        "stop" | "fail" => "failed",
        "timeout" => "timeout",
        "complete" | "done" => "done",
        _ => unreachable!("parse_control validated the action"),
    };
    srv.manager
        .store()
        .set_task_status(id, new_status)
        .map_err(dto::internal)?;
    if new_status == "running" {
        if let Ok(engine) = srv.manager.engine.lock() {
            engine.start();
        }
    }
    srv.manager.logs.info(&format!(
        "task {id}: {} -> {new_status} (action {action})",
        task.status
    ));
    Ok(json::o(vec![
        ("id", json::n(id as f64)),
        ("status", json::s(new_status)),
        ("mode", json::s("accepted")),
    ]))
}

/// GET /api/tasks/{id}/chat/status
pub fn chat_status(srv: &Server, id: i64) -> Result<J, J> {
    let running = srv.manager.engine.lock().map(|e| e.is_running()).unwrap_or(false);
    srv.manager
        .store()
        .get_task(id)
        .map_err(dto::internal)?
        .ok_or_else(|| dto::err_doc(404, "task not found"))?;
    Ok(json::o(vec![
        ("task_id", json::n(id as f64)),
        ("chat", json::s("available")),
        ("engine_running", json::b(running)),
    ]))
}

/// GET /api/tasks/{id}  (metadata view: hints + profile)
pub fn metadata(srv: &Server, id: i64) -> Result<J, J> {
    let t = srv
        .manager
        .store()
        .get_task(id)
        .map_err(dto::internal)?
        .ok_or_else(|| dto::err_doc(404, "task not found"))?;
    let hints = srv
        .manager
        .store()
        .list_nodes(t.exploration_id, &["hint"], 100)
        .map_err(dto::internal)?
        .iter()
        .map(|n| json::o(vec![("id", json::n(n.id as f64)), ("text", json::s(&n.payload))]))
        .collect::<Vec<J>>();
    let mut doc = t.doc();
    doc.set("hints", J::Arr(hints));
    doc.set(
        "llm_profile_id",
        if t.llm_profile_id.is_empty() {
            json::J::Null
        } else {
            json::s(&t.llm_profile_id)
        },
    );
    Ok(doc)
}

/// GET /api/tasks/{id}/intents
pub fn intents(srv: &Server, id: i64) -> Result<J, J> {
    let t = srv
        .manager
        .store()
        .get_task(id)
        .map_err(dto::internal)?
        .ok_or_else(|| dto::err_doc(404, "task not found"))?;
    let nodes = srv
        .manager
        .store()
        .list_nodes(t.exploration_id, &["intent"], 500)
        .map_err(dto::internal)?;
    let items: Vec<J> = nodes
        .iter()
        .map(|n| {
            json::o(vec![
                ("id", json::n(n.id as f64)),
                ("payload", json::s(&n.payload)),
                ("state", json::s(&n.state)),
                ("priority", json::n(n.priority as f64)),
                ("origin", json::s(&n.origin)),
            ])
        })
        .collect();
    Ok(json::o(vec![("items", J::Arr(items))]))
}

/// GET /api/tasks/{id}/activity
pub fn activity(srv: &Server, id: i64) -> Result<J, J> {
    let t = srv
        .manager
        .store()
        .get_task(id)
        .map_err(dto::internal)?
        .ok_or_else(|| dto::err_doc(404, "task not found"))?;
    let acts = srv
        .manager
        .store()
        .list_activity(t.exploration_id, 200)
        .map_err(dto::internal)?;
    let items: Vec<J> = acts
        .iter()
        .map(|a| {
            json::o(vec![
                ("id", json::n(a.id as f64)),
                ("worker", json::s(&a.worker)),
                ("kind", json::s(&a.kind)),
                ("tool", json::s(&a.tool)),
                ("is_error", json::b(a.is_error)),
                ("summary", json::s(&a.summary)),
                ("detail", json::s(&a.detail)),
                ("input_tokens", json::n(a.input_tokens as f64)),
                ("output_tokens", json::n(a.output_tokens as f64)),
                ("created_at", json::s(&a.created_at)),
            ])
        })
        .collect();
    Ok(json::o(vec![("items", J::Arr(items))]))
}

/// GET /api/llm  (the roma provider target of the session the engine drives)
pub fn llm_summary(srv: &Server) -> J {
    let model = {
        let data = srv.manager.state.store.data.lock().unwrap();
        data.config.get("model").cloned().unwrap_or(json::J::Null)
    };
    json::o(vec![
        ("configured_model", model),
        (
            "provider_count",
            json::n(romacode_server::provider::SPECS.len() as f64),
        ),
    ])
}

/// GET /api/llm/records  (the engine's call records)
pub fn llm_records(srv: &Server) -> Result<J, J> {
    let rows = srv.manager.store().list_llm_records(200).map_err(dto::internal)?;
    let usage = srv.manager.store().llm_usage_summary().map_err(dto::internal)?;
    let items: Vec<J> = rows
        .iter()
        .map(|r| {
            json::o(vec![
                ("id", json::n(r.id as f64)),
                ("ts", json::s(&r.ts)),
                ("model", json::s(&r.model)),
                ("profile_name", json::s(&r.profile_name)),
                ("session_id", json::s(&r.session_id)),
                ("task_id", json::s(&r.task_id)),
                ("worker", json::s(&r.worker)),
                ("latency_ms", json::n(r.latency_ms as f64)),
                ("input_tokens", json::n(r.input_tokens as f64)),
                ("output_tokens", json::n(r.output_tokens as f64)),
                ("status", json::s(&r.status)),
                ("error", json::s(&r.error)),
            ])
        })
        .collect();
    Ok(json::o(vec![("items", J::Arr(items)), ("usage", usage)]))
}

/// DELETE /api/llm/records
pub fn clear_llm_records(srv: &Server) -> Result<J, J> {
    let n = srv
        .manager
        .store()
        .exec("DELETE FROM llm_records", &[])
        .map_err(dto::internal)?;
    Ok(json::o(vec![("deleted", json::n(n as f64))]))
}
