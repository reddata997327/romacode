//! `server.rtools`: the rtools suite surface for the std-only server.
//!
//! The server links no third-party crates, so `rtools` is not linked in
//! process: the catalogue is baked in (`crate::rtools_catalog`, generated)
//! and every tool is executed by spawning the category binary
//! (`rtools-<cat>` / `rtools` for core). Tool ops travel as JSONL on stdout,
//! which the handler returns verbatim so a client can chain `rtools.ingest`.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::rtools_catalog;
use crate::AppState;
use std::sync::Arc;

pub const RTOOLS_GROUP_TAG: &str = "server.rtools";

/// Op ids this module serves, with method + path (mirrored in ROUTE_TABLE).
pub static RTOOLS_OPERATIONS: &[(&str, &str, &str)] = &[
    ("rtools.catalog", "GET", "/api/rtools"),
    ("rtools.tool", "GET", "/api/rtools/tool/:tool"),
    ("rtools.run", "POST", "/api/rtools/run"),
    ("rtools.ingest", "POST", "/api/rtools/ingest"),
];

/// Longest a spawned tool may run before it is killed.
const RUN_TIMEOUT_SECS: u64 = 120;

/// Category binaries: `core` is the `rtools` CLI, every other category crate
/// (`rtools-<cat>`) ships a bin named after the category id itself (`rc`, `db`, …).
fn bin_name(category: &str) -> String {
    if category == "core" {
        "rtools".to_string()
    } else {
        category.to_string()
    }
}

/// Resolve a category binary: `$ROMACODE_RTOOLS_BIN/<bin>` first, then the
/// directory next to the running server, then `PATH`.
fn resolve_bin(category: &str) -> Option<String> {
    let name = bin_name(category);
    if let Ok(dir) = std::env::var("ROMACODE_RTOOLS_BIN") {
        let p = std::path::Path::new(&dir).join(&name);
        if p.is_file() {
            return Some(p.display().to_string());
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let p = dir.join(&name);
            if p.is_file() {
                return Some(p.display().to_string());
            }
        }
    }
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(&name);
        if candidate.is_file() {
            return Some(candidate.display().to_string());
        }
    }
    None
}

struct CappedOutput {
    ok: bool,
    timed_out: bool,
    stdout: String,
    stderr: String,
    stdout_truncated: bool,
}

/// Drain a pipe to EOF on its own thread so the child can never deadlock on a full pipe,
/// while retaining at most `limit` bytes in memory.
fn drain_pipe<R>(mut reader: R, limit: usize) -> std::sync::mpsc::Receiver<(Vec<u8>, bool)>
where
    R: std::io::Read + Send + 'static,
{
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut kept = Vec::new();
        let mut truncated = false;
        let mut buf = [0u8; 8192];
        loop {
            match std::io::Read::read(&mut reader, &mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let take = (limit - kept.len()).min(n);
                    kept.extend_from_slice(&buf[..take]);
                    if take < n {
                        truncated = true;
                    }
                }
            }
        }
        let _ = tx.send((kept, truncated));
    });
    rx
}

fn run_capped(program: &str, args: &[String]) -> Option<CappedOutput> {
    run_capped_with_timeout(
        program,
        args,
        std::time::Duration::from_secs(RUN_TIMEOUT_SECS),
        8 * 1024 * 1024,
    )
}

fn run_capped_with_timeout(
    program: &str,
    args: &[String],
    timeout: std::time::Duration,
    output_limit: usize,
) -> Option<CappedOutput> {
    let mut child = std::process::Command::new(program)
        .args(args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .stdin(std::process::Stdio::null())
        .spawn()
        .ok()?;
    let out_rx = drain_pipe(child.stdout.take()?, output_limit);
    let err_rx = drain_pipe(child.stderr.take()?, output_limit);
    let start = std::time::Instant::now();
    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => {
                if start.elapsed() >= timeout {
                    timed_out = true;
                    let _ = child.kill();
                    break child.wait().ok();
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            Err(_) => {
                let _ = child.kill();
                break child.wait().ok();
            }
        }
    };
    let (out_bytes, stdout_truncated) = out_rx
        .recv_timeout(std::time::Duration::from_secs(2))
        .unwrap_or_else(|_| (Vec::new(), false));
    let (err_bytes, _) = err_rx
        .recv_timeout(std::time::Duration::from_secs(2))
        .unwrap_or_else(|_| (Vec::new(), false));
    Some(CappedOutput {
        ok: !timed_out && status.map(|s| s.success()).unwrap_or(false),
        timed_out,
        stdout: String::from_utf8_lossy(&out_bytes).into_owned(),
        stderr: String::from_utf8_lossy(&err_bytes).into_owned(),
        stdout_truncated,
    })
}

/// JSONL op tally: how many meta/node/edge/finding lines a run produced.
fn tally_jsonl(text: &str) -> (usize, usize, usize) {
    let mut nodes = 0usize;
    let mut edges = 0usize;
    let mut findings = 0usize;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if line.contains("\"op\":\"node\"") || line.contains("\"op\": \"node\"") {
            nodes += 1;
        } else if line.contains("\"op\":\"edge\"") || line.contains("\"op\": \"edge\"") {
            edges += 1;
        } else if line.contains("\"op\":\"finding\"") || line.contains("\"op\": \"finding\"") {
            findings += 1;
        }
    }
    (nodes, edges, findings)
}

fn err(status: u16, tag: &str, message: &str) -> Response {
    Response::json_v(
        status,
        &json::o(vec![
            ("_tag", json::s(tag)),
            ("message", json::s(message)),
        ]),
    )
}

/// One catalogue category as JSON.
fn category_json(cat: &rtools_catalog::CatRow) -> J {
    let tools: Vec<J> = cat
        .tools
        .iter()
        .map(|t| {
            json::o(vec![
                ("id", json::s(t.id)),
                ("purpose", json::s(t.purpose)),
                ("classic", json::s(t.classic)),
            ])
        })
        .collect();
    json::o(vec![
        ("id", json::s(cat.id)),
        ("title", json::s(cat.title)),
        ("tools", J::Arr(tools)),
    ])
}

fn tool_row_json(t: &rtools_catalog::ToolRow, category: &str) -> J {
    json::o(vec![
        ("id", json::s(t.id)),
        ("purpose", json::s(t.purpose)),
        ("classic", json::s(t.classic)),
        ("category", json::s(category)),
    ])
}

fn field_str(body: &Option<J>, key: &str) -> Option<String> {
    body.as_ref()
        .and_then(|b| b.get(key))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

fn field_arr(body: &Option<J>, key: &str) -> Vec<String> {
    body.as_ref()
        .and_then(|b| b.get(key))
        .and_then(|v| v.as_arr())
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default()
}

fn rtools_run(req: &Request) -> Response {
    let body = req.body_json();
    let tool = match field_str(&body, "tool") {
        Some(t) if !t.is_empty() => t,
        _ => return err(400, "BadRequestError", "`tool` is required"),
    };
    let eng = match field_str(&body, "eng") {
        Some(e) if !e.is_empty() => e,
        _ => return err(400, "BadRequestError", "`eng` is required"),
    };
    let cat = match rtools_catalog::category_of(&tool) {
        Some(c) => c,
        None => return err(404, "NotFoundError", &format!("unknown rtools tool: {tool}")),
    };
    if rtools_catalog::find_tool(&tool).is_none() {
        return err(404, "NotFoundError", &format!("unknown rtools tool: {tool}"));
    }
    let program = match resolve_bin(cat.id) {
        Some(p) => p,
        None => {
            let pkg = if cat.id == "core" {
                "rtools-core".to_string()
            } else {
                format!("rtools-{}", cat.id)
            };
            return err(
                503,
                "ServiceUnavailableError",
                &format!(
                    "rtools binary `{}` not found (build it with `cargo build -p {pkg}` or set ROMACODE_RTOOLS_BIN)",
                    bin_name(cat.id),
                ),
            );
        }
    };

    // Both shapes take the tool id first: `rtools <tool>` (core) and
    // `<cat> <tool>` (a category binary) parse the id as their first arg.
    let mut args: Vec<String> = vec![tool.clone()];
    args.push("--eng".to_string());
    args.push(eng.clone());
    args.push("-o".to_string());
    args.push("-".to_string());
    for extra in field_arr(&body, "args") {
        args.push(extra);
    }

    let outcome = match run_capped(&program, &args) {
        Some(r) => r,
        None => return err(500, "InternalError", &format!("failed to spawn {program}")),
    };
    let (nodes, edges, findings) = tally_jsonl(&outcome.stdout);
    let status_code = if outcome.ok { 200 } else if outcome.timed_out { 504 } else { 500 };
    Response::json_v(
        status_code,
        &json::o(vec![
            ("tool", json::s(&tool)),
            ("eng", json::s(&eng)),
            ("category", json::s(cat.id)),
            ("ok", json::b(outcome.ok)),
            ("timed_out", json::b(outcome.timed_out)),
            ("stdout_truncated", json::b(outcome.stdout_truncated)),
            ("nodes", json::n(nodes as f64)),
            ("edges", json::n(edges as f64)),
            ("findings", json::n(findings as f64)),
            ("jsonl", json::s(&outcome.stdout)),
            ("stderr", json::s(&outcome.stderr)),
        ]),
    )
}

fn rtools_ingest(req: &Request) -> Response {
    let body = req.body_json();
    let fragments = field_arr(&body, "fragments");
    let inline = field_str(&body, "jsonl");
    if fragments.is_empty() && inline.is_none() {
        return err(
            400,
            "BadRequestError",
            "provide `fragments` (paths) or `jsonl` (inline fragment stream)",
        );
    }
    let program = match resolve_bin("core") {
        Some(p) => p,
        None => {
            return err(
                503,
                "ServiceUnavailableError",
                "rtools binary not found (build it with `cargo build -p rtools-core` or set ROMACODE_RTOOLS_BIN)",
            )
        }
    };

    // Inline fragments ride a temp file so the CLI's path contract holds.
    let mut temp: Option<std::path::PathBuf> = None;
    let mut paths: Vec<String> = fragments.clone();
    if let Some(text) = inline {
        let name = format!(
            "rtools-frag-{}-{}.jsonl",
            std::process::id(),
            crate::request_tracing::random_hex(6)
        );
        let p = std::env::temp_dir().join(name);
        if let Err(e) = std::fs::write(&p, text.as_bytes()) {
            return err(500, "InternalError", &format!("cannot write temp fragment: {e}"));
        }
        paths.push(p.display().to_string());
        temp = Some(p);
    }

    let mut args: Vec<String> = vec!["ingest".to_string()];
    args.extend(paths.iter().cloned());
    args.push("-o".to_string());
    args.push("-".to_string());

    let result = run_capped(&program, &args);
    if let Some(p) = temp {
        let _ = std::fs::remove_file(p);
    }
    let outcome = match result {
        Some(r) => r,
        None => return err(500, "InternalError", &format!("failed to spawn {program}")),
    };
    if !outcome.ok {
        if outcome.timed_out {
            return err(504, "TimeoutError", "rtools ingest timed out");
        }
        return err(500, "InternalError", &format!("rtools ingest failed: {}", outcome.stderr.trim()));
    }
    // `rtools ingest -o -` already emits the graph document.
    Response::json(200, outcome.stdout)
}

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    match op {
        "rtools.catalog" => {
            let cats: Vec<J> = rtools_catalog::CATEGORIES.iter().map(category_json).collect();
            let total: usize = rtools_catalog::CATEGORIES.iter().map(|c| c.tools.len()).sum();
            Response::json_v(
                200,
                &json::o(vec![
                    ("categories", J::Arr(cats)),
                    ("tool_count", json::n(total as f64)),
                ]),
            )
        }
        "rtools.tool" => {
            let tool = params
                .iter()
                .find(|(k, _)| k == "tool")
                .map(|(_, v)| v.clone())
                .or_else(|| req.query.get("tool").cloned())
                .unwrap_or_default();
            let cat = match rtools_catalog::category_of(&tool) {
                Some(c) => c,
                None => return err(404, "NotFoundError", &format!("unknown rtools tool: {tool}")),
            };
            match rtools_catalog::find_tool(&tool) {
                Some(t) => Response::json_v(200, &tool_row_json(t, cat.id)),
                None => err(404, "NotFoundError", &format!("unknown rtools tool: {tool}")),
            }
        }
        "rtools.run" => rtools_run(req),
        "rtools.ingest" => rtools_ingest(req),
        _ => Response::empty(404),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bin_names_map_core_to_rtools() {
        assert_eq!(bin_name("core"), "rtools");
        assert_eq!(bin_name("rc"), "rc");
    }

    #[test]
    fn jsonl_tally_counts_ops() {
        let text = "{\"op\":\"meta\"}\n{\"op\":\"node\"}\n{\"op\":\"node\"}\n{\"op\":\"edge\"}\n{\"op\":\"finding\"}\n";
        assert_eq!(tally_jsonl(text), (2, 1, 1));
    }

    #[test]
    fn runner_drains_output_larger_than_pipe_buffer() {
        let script = "i=0; while [ $i -lt 5000 ]; do printf '01234567890123456789\\n'; i=$((i+1)); done";
        let args = vec!["-c".to_string(), script.to_string()];
        let out = run_capped_with_timeout("/bin/sh", &args, std::time::Duration::from_secs(10), 1024 * 1024).unwrap();
        assert!(out.ok, "stderr: {}", out.stderr);
        assert!(!out.timed_out);
        assert_eq!(out.stdout.len(), 105_000, "expected all 105 KB retained: {} (truncated={})", out.stdout.len(), out.stdout_truncated);
    }

    #[test]
    fn runner_reports_and_kills_on_timeout() {
        let args = vec!["-c".to_string(), "exec sleep 5".to_string()];
        let start = std::time::Instant::now();
        let out = run_capped_with_timeout("/bin/sh", &args, std::time::Duration::from_millis(150), 1024).unwrap();
        assert!(out.timed_out);
        assert!(!out.ok);
        assert!(start.elapsed() < std::time::Duration::from_secs(3));
    }
}
