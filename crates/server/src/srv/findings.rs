//! Findings endpoints: list / create (manual) / get / status / delete / stats
//! (Roma: server/findings.go, plain functions over `&Server`).

use super::dto::{self, FindingReq};
use super::Server;
use romacode_server::json::{self, J};

/// GET /api/exploration/findings?task=<id>
pub fn list(srv: &Server, query: &[(String, String)]) -> Result<J, J> {
    let task_id: i64 = match query.iter().find(|(k, _)| k == "task").and_then(|(_, v)| v.parse().ok()) {
        Some(v) => v,
        None => {
            // no task filter -> the server's task filter, else the most recent task
            let filtered = *srv.task_filter.lock().unwrap();
            filtered.or_else(|| {
                srv.manager
                    .store()
                    .list_tasks(1)
                    .ok()
                    .and_then(|v| v.first().map(|t| t.id))
            }).ok_or_else(|| dto::err_doc(404, "no tasks"))?
        }
    };
    let findings = srv.manager.store().list_findings(task_id).map_err(dto::internal)?;
    let items: Vec<J> = findings
        .iter()
        .map(|f| {
            json::o(vec![
                ("id", json::n(f.id as f64)),
                ("task_id", json::n(f.task_id as f64)),
                ("vulnclass", json::s(&f.vulnclass)),
                ("name", json::s(&f.name)),
                ("severity", json::s(&f.severity)),
                ("summary", json::s(&f.summary)),
                ("evidence", json::s(&f.evidence)),
                ("worker", json::s(&f.worker)),
                ("status", json::s(&f.status)),
                ("created_at", json::s(&f.created_at)),
            ])
        })
        .collect();
    Ok(json::o(vec![
        ("items", J::Arr(items)),
        ("task_id", json::n(task_id as f64)),
    ]))
}

/// POST /api/exploration/findings  {task?, vulnclass, name, severity, ...}
pub fn create(srv: &Server, req: &J) -> Result<J, J> {
    let req: FindingReq = dto::parse_finding(req).map_err(|e| dto::err_doc(400, &e))?;
    let task_id = if req.task > 0 {
        req.task
    } else {
        srv.task_filter
            .lock()
            .unwrap()
            .unwrap_or_else(|| {
                srv.manager
                    .store()
                    .list_tasks(1)
                    .ok()
                    .and_then(|v| v.first().map(|t| t.id))
                    .unwrap_or(0)
            })
    };
    if task_id <= 0 {
        return Err(dto::err_doc(400, "task context required (open a task first)"));
    }
    let sev = romacode_server::agent::triage::normalize(&req.severity);
    let id = srv
        .manager
        .store()
        .record_finding(task_id, None, &req.vulnclass, &req.name, &sev, &req.summary, &req.evidence, "operator")
        .map_err(dto::internal)?;
    Ok(json::o(vec![
        ("id", json::n(id as f64)),
        ("severity", json::s(&sev)),
    ]))
}

/// GET /api/exploration/findings/{id}?task=<id>
pub fn get(srv: &Server, id: i64, query: &[(String, String)]) -> Result<J, J> {
    let task_id = resolve_task(srv, query)?;
    let f = srv
        .manager
        .store()
        .get_finding(task_id, id)
        .map_err(dto::internal)?
        .ok_or_else(|| dto::err_doc(404, "finding not found"))?;
    Ok(json::o(vec![
        ("id", json::n(f.id as f64)),
        ("task_id", json::n(f.task_id as f64)),
        ("vulnclass", json::s(&f.vulnclass)),
        ("name", json::s(&f.name)),
        ("severity", json::s(&f.severity)),
        ("summary", json::s(&f.summary)),
        ("evidence", json::s(&f.evidence)),
        ("worker", json::s(&f.worker)),
        ("status", json::s(&f.status)),
        ("created_at", json::s(&f.created_at)),
    ]))
}

/// PATCH/POST /api/exploration/findings/{id}/status  {status}
pub fn set_status(srv: &Server, id: i64, req: &J, query: &[(String, String)]) -> Result<J, J> {
    let task_id = resolve_task(srv, query)?;
    let status = dto::parse_finding_status(req).map_err(|e| dto::err_doc(400, &e))?;
    let n = srv
        .manager
        .store()
        .set_finding_status(task_id, id, &status)
        .map_err(|e| dto::err_doc(400, &e.0))?;
    if n == 0 {
        return Err(dto::err_doc(404, "finding not found"));
    }
    Ok(json::o(vec![("id", json::n(id as f64)), ("status", json::s(&status))]))
}

/// DELETE /api/exploration/findings/{id}?task=<id>
pub fn delete(srv: &Server, id: i64, query: &[(String, String)]) -> Result<J, J> {
    let task_id = resolve_task(srv, query)?;
    let n = srv.manager.store().delete_finding(task_id, id).map_err(dto::internal)?;
    if n == 0 {
        return Err(dto::err_doc(404, "finding not found"));
    }
    Ok(json::o(vec![("deleted", json::n(id as f64))]))
}

/// GET /api/exploration/findings/stats?task=<id>
pub fn stats(srv: &Server, query: &[(String, String)]) -> Result<J, J> {
    let task_id = resolve_task(srv, query)?;
    let by_sev = srv.manager.store().finding_stats(task_id).map_err(dto::internal)?;
    let doc: Vec<J> = by_sev
        .into_iter()
        .map(|(sev, n)| json::o(vec![("severity", json::s(&sev)), ("count", json::n(n as f64))]))
        .collect();
    Ok(json::o(vec![
        ("by_severity", J::Arr(doc)),
        ("task_id", json::n(task_id as f64)),
    ]))
}

fn resolve_task(srv: &Server, query: &[(String, String)]) -> Result<i64, J> {
    let explicit = query
        .iter()
        .find(|(k, _)| k == "task")
        .and_then(|(_, v)| v.parse::<i64>().ok());
    explicit
        .or(*srv.task_filter.lock().unwrap())
        .or_else(|| {
            srv.manager
                .store()
                .list_tasks(1)
                .ok()
                .and_then(|v| v.first().map(|t| t.id))
        })
        .ok_or_else(|| dto::err_doc(404, "no tasks"))
}
