//! Task endpoints: list / create / get / delete / goals / graph / report
//! (Roma: server/tasks.go, plain functions over `&Server`).

use super::constants as c;
use super::dto;
use super::{RomaError, Server};
use romacode_server::json::{self, J};

/// GET /api/tasks
pub fn list(srv: &Server) -> J {
    let tasks = srv.manager.store().list_tasks(500).unwrap_or_default();
    json::o(vec![
        ("items", J::Arr(tasks.iter().map(|t| t.doc()).collect())),
    ])
}

/// POST /api/tasks  {name, description, goal, run}
pub fn create(srv: &Server, req: &J) -> Result<J, J> {
    let (name, description, goal, run) = dto::parse_create_task(req).map_err(|e| dto::err_doc(400, &e))?;
    let task = srv
        .manager
        .store()
        .create_task(&name, &description, &goal)
        .map_err(|e| dto::internal(e))?;
    let status = if run { c::TASK_RUNNING } else { c::TASK_CREATED };
    let _ = srv.manager.store().set_task_status(task.id, status);
    if run {
        if let Ok(engine) = srv.manager.engine.lock() {
            engine.start();
        }
    }
    srv.manager
        .logs
        .info(&format!("task {} created: {}", task.id, name));
    Ok(json::o(vec![
        ("id", json::n(task.id as f64)),
        ("name", json::s(&task.name)),
        ("status", json::s(status)),
        ("exploration_id", json::n(task.exploration_id as f64)),
    ]))
}

/// GET /api/tasks/{id}
pub fn get(srv: &Server, id: i64) -> Result<J, J> {
    let t = srv
        .manager
        .store()
        .get_task(id)
        .map_err(dto::internal)?
        .ok_or_else(|| dto::err_doc(404, "task not found"))?;
    let overview = srv
        .manager
        .store()
        .graph_overview(t.exploration_id)
        .map_err(dto::internal)?;
    let mut doc = t.doc();
    doc.set("graph", overview);
    Ok(doc)
}

/// DELETE /api/tasks/{id}
pub fn delete(srv: &Server, id: i64) -> Result<J, J> {
    let n = srv.manager.store().delete_task(id).map_err(dto::internal)?;
    if n == 0 {
        return Err(dto::err_doc(404, "task not found"));
    }
    Ok(json::o(vec![("deleted", json::n(id as f64))]))
}

/// GET /api/tasks/{id}/goals
pub fn list_goals(srv: &Server, id: i64) -> Result<J, J> {
    let t = srv
        .manager
        .store()
        .get_task(id)
        .map_err(dto::internal)?
        .ok_or_else(|| dto::err_doc(404, "task not found"))?;
    let goals = srv
        .manager
        .store()
        .list_nodes(t.exploration_id, &["goal"], 200)
        .map_err(dto::internal)?;
    let items: Vec<J> = goals
        .iter()
        .map(|g| json::o(vec![("id", json::n(g.id as f64)), ("text", json::s(&g.payload)), ("state", json::s(&g.state))]))
        .collect();
    Ok(json::o(vec![("items", J::Arr(items))]))
}

/// POST /api/tasks/{id}/goals  {goals: [...]}
pub fn set_goals(srv: &Server, id: i64, req: &J) -> Result<J, J> {
    let goals = dto::parse_goals(req).map_err(|e| dto::err_doc(400, &e))?;
    let t = srv
        .manager
        .store()
        .get_task(id)
        .map_err(dto::internal)?
        .ok_or_else(|| dto::err_doc(404, "task not found"))?;
    // a fresh set of goals replaces the old one in the run's registries
    let key = format!("task-{}", t.exploration_id);
    let ids = romacode_server::agent::goals::set_goals(&key, &goals, "operator");
    // a new goal pulls a finished task back to running (Go set_goals semantics)
    if t.is_finished() {
        let _ = srv.manager.store().set_task_status(t.id, c::TASK_RUNNING);
    }
    if let Ok(engine) = srv.manager.engine.lock() {
        engine.start();
    }
    Ok(json::o(vec![
        ("registered", json::n(ids.len() as f64)),
        ("status", json::s("accepted")),
    ]))
}

/// GET /api/tasks/{id}/report
pub fn report(srv: &Server, id: i64) -> Result<J, J> {
    let md = super::report::render(srv.manager.store(), id).map_err(|e| dto::internal(RomaError(e.0)))?;
    Ok(json::o(vec![
        ("task_id", json::n(id as f64)),
        ("markdown", json::s(&md)),
    ]))
}

/// POST /api/tasks/{id}/report  (render + persist)
pub fn save_report(srv: &Server, id: i64) -> Result<J, J> {
    let md = super::report::save(srv.manager.store(), id).map_err(|e| dto::internal(e))?;
    Ok(json::o(vec![
        ("task_id", json::n(id as f64)),
        ("saved", json::b(true)),
        ("markdown", json::s(&md)),
    ]))
}

/// GET /api/tasks/{id}/quality
pub fn quality(srv: &Server, id: i64) -> Result<J, J> {
    super::report::score(srv.manager.store(), id).map_err(dto::internal)
}
