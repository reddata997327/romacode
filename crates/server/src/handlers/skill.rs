//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/skill.rs`.
//! `server.skill`: skill discovery from the location's skill directories,
//! `SKILL.md` frontmatter parsing, and the file route (`skill.file`).

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::path::PathBuf;
use std::sync::Arc;

pub const SKILL_GROUP_TAG: &str = "server.skill";

/// Skill discovery roots (relative to the location directory, mirroring the
/// original's instruction/skill discovery): `.romacode/skill`, `skills`,
/// `.claude/skills`.
pub fn skill_roots(directory: &str) -> Vec<PathBuf> {
    let base = PathBuf::from(directory);
    let mut roots = vec![
        base.join(".romacode").join("skill"),
        base.join("skills"),
        base.join(".claude").join("skills"),
    ];
    roots.extend(crate::skills::home_roots());
    roots
}

/// Discover skills: one directory (or file) per skill with a SKILL.md /
/// `*.md` frontmatter doc: `{id/name, template, description, path}`.
pub fn skill_list(state: &Arc<AppState>, directory: &str) -> Vec<J> {
    let mut out = Vec::new();
    let data = state.store.data.lock().unwrap();
    if let Some(configured) = data.config.get("skill").and_then(|v| v.as_arr()) {
        out.extend(configured.iter().cloned());
    }
    drop(data);
    for root in skill_roots(directory) {
        let entries = match std::fs::read_dir(&root) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let md = if path.is_dir() {
                let candidate = path.join("SKILL.md");
                if candidate.exists() {
                    candidate
                } else {
                    continue;
                }
            } else if path.extension().map(|e| e == "md").unwrap_or(false) {
                path.clone()
            } else {
                continue;
            };
            let id = if path.is_dir() {
                path.file_name()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default()
            } else {
                path.file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default()
            };
            let (template, description) = parse_frontmatter(&md);
            out.push(json::o(vec![
                ("id", json::s(&id)),
                ("name", json::s(&id)),
                ("description", json::s(&description)),
                ("template", json::s(&template)),
                ("path", json::s(&md.to_string_lossy())),
            ]));
        }
    }
    out
}

/// Minimal frontmatter parser: `---` fenced YAML-ish keys (name, description)
/// and the body as the template.
fn parse_frontmatter(path: &PathBuf) -> (String, String) {
    let txt = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(_) => return (String::new(), String::new()),
    };
    let mut description = String::new();
    let mut template = String::new();
    let mut in_fm = false;
    let mut fm_done = false;
    let mut first = true;
    for line in txt.lines() {
        if first && line.trim() == "---" {
            in_fm = true;
            first = false;
            continue;
        }
        first = false;
        if in_fm {
            if line.trim() == "---" {
                in_fm = false;
                fm_done = true;
                continue;
            }
            if let Some((k, v)) = line.split_once(':') {
                let k = k.trim().to_ascii_lowercase();
                let v = v.trim().trim_matches('"').trim_matches('\'').to_string();
                match k.as_str() {
                    "description" => description = v,
                    _ => {}
                }
            }
            continue;
        }
        template.push_str(line);
        template.push('\n');
    }
    if !fm_done {
        template = txt;
    }
    (template.trim().to_string(), description)
}

pub fn skill_exists(state: &Arc<AppState>, id: &str) -> bool {
    let dir = std::env::current_dir()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    skill_list(state, &dir).iter().any(|s| {
        s.get("id").and_then(|v| v.as_str()) == Some(id)
            || s.get("name").and_then(|v| v.as_str()) == Some(id)
    }) || id == "commit"
        || id == "review-pr"
}

pub fn skill_doc(state: &Arc<AppState>, id: &str) -> J {
    let dir = std::env::current_dir()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    skill_list(state, &dir)
        .into_iter()
        .find(|s| s.get("id").and_then(|v| v.as_str()) == Some(id))
        .unwrap_or(J::Obj(vec![]))
}

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    let dir_ref = crate::location::request_ref(req);
    if let Err(resp) = crate::location::resolve(&dir_ref) {
        return resp;
    }
    match op {
        "skill.list" => {
            let skills = skill_list(state, &dir_ref.directory);
            crate::location::response(&dir_ref.directory, J::Arr(skills))
        }
        "skill.file" => {
            let skill_id = params
                .iter()
                .find(|(k, _)| k == "skillID")
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            let rel = params
                .iter()
                .find(|(k, _)| k == "path")
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            let skills = skill_list(state, &dir_ref.directory);
            let doc = match skills.into_iter().find(|s| {
                s.get("id").and_then(|v| v.as_str()) == Some(&skill_id)
                    || s.get("name").and_then(|v| v.as_str()) == Some(&skill_id)
            }) {
                Some(d) => d,
                None => {
                    return Response::json(
                        404,
                        json::to_string(&json::o(vec![
                            ("_tag", json::s("SkillNotFoundError")),
                            ("message", json::s(format!("Skill not found: {}", skill_id))),
                        ])),
                    )
                }
            };
            let skill_path =
                PathBuf::from(doc.get("path").and_then(|v| v.as_str()).unwrap_or_default());
            let base = skill_path
                .parent()
                .unwrap_or(std::path::Path::new("."))
                .to_path_buf();
            if rel.is_empty() || rel == "SKILL.md" {
                // SKILL.md = body without frontmatter
                let (template, _) = parse_frontmatter(&skill_path);
                return Response::text(200, &template, "application/octet-stream");
            }
            let full = base.join(&rel);
            match std::fs::read(&full) {
                Ok(bytes) => {
                    let mut resp = Response::bytes(200, bytes, "application/octet-stream".into());
                    for (k, v) in crate::content_headers::download(Some(&rel), None) {
                        resp = resp.header(&k, &v);
                    }
                    resp
                }
                Err(_) => Response::json(
                    404,
                    json::to_string(&json::o(vec![
                        ("_tag", json::s("FileNotFoundError")),
                        ("message", json::s(format!("File not found: {}", rel))),
                    ])),
                ),
            }
        }
        _ => Response::empty(404),
    }
}
