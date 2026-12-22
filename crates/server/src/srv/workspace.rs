//! Workspace readers: path-confined list + read under the engine work dir
//! (Roma: server/workspace.rs, roma's own confinement helpers).

use super::dto;
use super::Server;
use romacode_server::json::{self, J};

fn resolve_confined(work_dir: &std::path::Path, rel: &str) -> std::path::PathBuf {
    let clean = rel.trim_start_matches('/');
    let p = work_dir.join(clean);
    match p.canonicalize() {
        Ok(p2) if p2.starts_with(work_dir) => p2,
        _ => work_dir.join(clean),
    }
}

/// GET /api/workspace/list?path=.
pub fn list(srv: &Server, query: &[(String, String)]) -> Result<J, J> {
    let rel = query
        .iter()
        .find(|(k, _)| k == "path")
        .map(|(_, v)| v.clone())
        .unwrap_or_else(|| ".".into());
    let dir = resolve_confined(&srv.manager.work_dir, &rel);
    let entries = std::fs::read_dir(&dir)
        .map_err(|e| dto::err_doc(404, &format!("read_dir {rel}: {e}")))?;
    let mut items: Vec<J> = Vec::new();
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
        let size = e.metadata().map(|m| m.len()).unwrap_or(0);
        items.push(json::o(vec![
            ("name", json::s(&name)),
            ("dir", json::b(is_dir)),
            ("size", json::n(size as f64)),
        ]));
    }
    items.sort_by_key(|v: &J| {
        (
            !v.get("dir").and_then(|d| d.as_bool()).unwrap_or(false),
            v.get("name").and_then(|n| n.as_str()).unwrap_or("").to_string(),
        )
    });
    Ok(json::o(vec![("path", json::s(&rel)), ("items", J::Arr(items))]))
}

/// GET /api/workspace/read?path=...
pub fn read(srv: &Server, query: &[(String, String)]) -> Result<J, J> {
    let rel = query
        .iter()
        .find(|(k, _)| k == "path")
        .map(|(_, v)| v.clone())
        .ok_or_else(|| dto::err_doc(400, "path is required"))?;
    let path = resolve_confined(&srv.manager.work_dir, &rel);
    let bytes = std::fs::read(&path)
        .map_err(|e| dto::err_doc(404, &format!("read {rel}: {e}")))?;
    let text = String::from_utf8_lossy(&bytes);
    Ok(json::o(vec![
        ("path", json::s(&rel)),
        ("content", json::s(&super::util::trunc(&text, 100_000))),
        ("bytes", json::n(bytes.len() as f64)),
    ]))
}
