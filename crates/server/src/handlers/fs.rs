//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/fs.rs`.
//! `server.fs`: read (ETag/Last-Modified/single-Range/304/416), list,
//! find (recursive ranked, glob-aware), tree (directory tree with sizes and
//! totals), write (raw body + parent dirs), watch/unwatch (24h TTL registry,
//! local-environment gate). Entries carry size/mtime metadata. Std-only.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::content_headers;
use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::location;
use crate::range::{self, Parsed};
use crate::request_tracing::Trace;
use crate::AppState;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const FS_GROUP_TAG: &str = "server.fs";
/// Watched files expire after 24 hours.
pub const WATCH_TTL_MS: f64 = 24.0 * 3600.0 * 1000.0;

fn mtime_ms(meta: &std::fs::Metadata) -> u64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn resolve_path(dir: &str, rel: &str) -> PathBuf {
    let p = Path::new(rel);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        Path::new(dir).join(rel)
    }
}

/// fs.read: strip the `/api/fs/read/` prefix + percent-decode the wildcard
/// (failure -> FileNotFoundError). Read-confined: no leading `/`.
fn decode_read_path(state: &Arc<AppState>, req: &Request, raw: &str) -> Result<String, Response> {
    let decoded = crate::httpd::url_decode(raw);
    if decoded.starts_with('/') {
        return Err(file_not_found(&decoded));
    }
    Ok(decoded)
}

fn file_not_found(path: &str) -> Response {
    Response::json(
        404,
        json::to_string(&json::o(vec![
            ("_tag", json::s("FileNotFoundError")),
            ("message", json::s(format!("File not found: {}", path))),
        ])),
    )
}

fn service_unavailable(service: &str) -> Response {
    Response::json(
        503,
        json::to_string(&json::o(vec![
            ("_tag", json::s("ServiceUnavailableError")),
            ("message", json::s(service)),
            ("service", json::s(service)),
        ])),
    )
}

fn handle_read(state: &Arc<AppState>, req: &Request, raw: &str) -> Response {
    let dir_ref = location::request_ref(req);
    let dir = match location::resolve(&dir_ref) {
        Ok(d) => d,
        Err(r) => return r,
    };
    let rel = match decode_read_path(state, req, raw) {
        Ok(r) => r,
        Err(resp) => return resp,
    };
    let full = resolve_path(dir.to_str().unwrap_or("."), &rel);
    let meta = match std::fs::metadata(&full) {
        Ok(m) if m.is_file() => m,
        _ => return file_not_found(&rel),
    };
    let size = meta.len();
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let etag = content_headers::weak_etag(size, mtime);
    let last_modified = crate::httpd::rfc1123(mtime as f64);

    // conditional GET: If-None-Match or If-Modified-Since -> 304
    if req.method == "GET" || req.method == "HEAD" {
        if let Some(inm) = req.header("if-none-match") {
            let matches = inm.trim() == "*" || {
                inm.split(',')
                    .map(|c| c.trim().trim_start_matches("W/"))
                    .any(|c| c == etag.trim_start_matches("W/"))
            };
            if matches {
                let mut resp = Response::empty(304);
                for (k, v) in validator_headers(&etag, &last_modified) {
                    resp = resp.header(&k, &v);
                }
                return resp;
            }
        } else if let Some(ims) = req.header("if-modified-since") {
            if ims.trim() == last_modified {
                let mut resp = Response::empty(304);
                for (k, v) in validator_headers(&etag, &last_modified) {
                    resp = resp.header(&k, &v);
                }
                return resp;
            }
        }
    }

    let body = match std::fs::read(&full) {
        Ok(b) => b,
        Err(e) => return location::location_errors(e, &rel),
    };

    // Range: single range only; gated by If-Range (strong etag or exact date)
    let mut status = 200;
    let mut out = body;
    let mut extra: Vec<(String, String)> = Vec::new();
    let headers = content_headers::download(Some(&rel), None);
    if let Some(range_header) = req.header("range") {
        if range::if_range_allows(req.header("if-range"), &etag, &last_modified) {
            match range::parse(Some(range_header), size) {
                Some(Parsed::Range { start, end }) => {
                    let start = start as usize;
                    let end = (end as usize).min(out.len().saturating_sub(1));
                    if start <= end {
                        out = out[start..=end].to_vec();
                        status = 206;
                        extra.push((
                            "content-range".into(),
                            format!("bytes {}-{}/{}", start, end, size),
                        ));
                    }
                }
                Some(Parsed::Unsatisfiable) => {
                    let mut resp = Response::empty(416);
                    resp.headers = headers;
                    resp = resp
                        .header("accept-ranges", "bytes")
                        .header("content-range", &format!("bytes */{}", size));
                    return resp;
                }
                None => {} // malformed -> 200 whole body
            }
        }
    }
    extra.push(("accept-ranges".into(), "bytes".into()));
    extra.push(("etag".into(), etag));
    extra.push(("last-modified".into(), last_modified));
    let mut resp = Response::bytes(status, out, "application/octet-stream".into());
    resp.headers = headers;
    for (k, v) in extra {
        resp = resp.header(&k, &v);
    }
    resp
}

fn validator_headers(etag: &str, last_modified: &str) -> Vec<(String, String)> {
    vec![
        ("etag".into(), etag.into()),
        ("last-modified".into(), last_modified.into()),
    ]
}

/// fs.list: direct children only; entry paths stay relative to the location.
fn handle_list(state: &Arc<AppState>, req: &Request) -> Response {
    let dir_ref = location::request_ref(req);
    let dir = match location::resolve(&dir_ref) {
        Ok(d) => d,
        Err(r) => return r,
    };
    let target = match req.query.get("path") {
        Some(p) if !p.is_empty() => resolve_path(dir.to_str().unwrap_or("."), p),
        _ => dir.clone(),
    };
    let entries = match std::fs::read_dir(&target) {
        Ok(rd) => rd,
        Err(e) => return location::location_errors(e, &dir.to_string_lossy()),
    };
    let base = dir.to_string_lossy().into_owned();
    let mut out: Vec<J> = Vec::new();
    for entry in entries.flatten() {
        let full = entry.path();
        let file_type = entry.file_type().ok();
        let is_dir = file_type.map(|t| t.is_dir()).unwrap_or(false);
        let is_link = file_type.map(|t| t.is_symlink()).unwrap_or(false);
        let meta = entry.metadata().ok();
        let size = meta.as_ref().filter(|_| !is_dir).map(|m| m.len()).unwrap_or(0);
        let modified = meta.as_ref().map(mtime_ms).unwrap_or(0);
        let name = entry.file_name().to_string_lossy().into_owned();
        let rel = full
            .strip_prefix(&base)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|_| full.to_string_lossy().into_owned());
        let rel = rel.trim_start_matches('/').to_string();
        out.push(json::o(vec![
            ("path", json::s(&rel)),
            ("type", json::s(if is_dir { "directory" } else { "file" })),
            ("size", json::n(size as f64)),
            ("modified", json::n(modified as f64)),
            ("hidden", json::b(name.starts_with('.'))),
            ("symlink", json::b(is_link)),
        ]));
    }
    out.sort_by(|a, b| {
        let ap = a.get("path").and_then(|v| v.as_str()).unwrap_or("");
        let bp = b.get("path").and_then(|v| v.as_str()).unwrap_or("");
        ap.cmp(bp)
    });
    crate::location::response(&base, J::Arr(out))
}

/// fs.find: recursive ranked entries (substring match on the file name).
fn handle_find(state: &Arc<AppState>, req: &Request) -> Response {
    let dir_ref = location::request_ref(req);
    let dir = match location::resolve(&dir_ref) {
        Ok(d) => d,
        Err(r) => return r,
    };
    let query = req.query.get("query").cloned().unwrap_or_default();
    if query.is_empty() {
        return crate::middleware::schema_error::invalid_request(
            "query is required",
            Some("query"),
        );
    }
    let type_filter = req
        .query
        .get("type")
        .cloned()
        .filter(|t| t == "file" || t == "directory");
    let limit = req
        .query
        .get("limit")
        .and_then(|l| l.parse::<usize>().ok())
        .unwrap_or(50)
        .max(1);
    let base = dir.to_string_lossy().into_owned();
    let q = query.to_lowercase();
    let glob = q.contains('*') || q.contains('?');
    let mut scored: Vec<(i64, J)> = Vec::new();
    walk_ranked(&base, &base, &q, glob, type_filter.as_deref(), 0, 3, &mut scored);
    scored.sort_by(|a, b| b.0.cmp(&a.0));
    let entries: Vec<J> = scored.into_iter().take(limit).map(|(_, e)| e).collect();
    crate::location::response(&base, J::Arr(entries))
}

fn walk_ranked(
    base: &str,
    dir: &str,
    query: &str,
    glob: bool,
    type_filter: Option<&str>,
    depth: usize,
    max_depth: usize,
    out: &mut Vec<(i64, J)>,
) {
    if depth > max_depth || out.len() > 500 {
        return;
    }
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let full = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
            if is_dir {
                if name.starts_with('.') || name == "node_modules" || name == "target" {
                    continue;
                }
                walk_ranked(
                    base,
                    &full.to_string_lossy(),
                    query,
                    glob,
                    type_filter,
                    depth + 1,
                    max_depth,
                    out,
                );
            }
            let type_name = if is_dir { "directory" } else { "file" };
            if let Some(tf) = type_filter {
                if tf != type_name {
                    continue;
                }
            }
            let rel = full
                .strip_prefix(base)
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|_| full.to_string_lossy().into_owned())
                .trim_start_matches('/')
                .to_string();
            let lname = name.to_lowercase();
            let score = if glob {
                // `*` / `?` wildcards: a name match beats a path match (patterns with `/` match the path).
                if !query.contains('/') && glob_match(query, &lname) {
                    90
                } else if glob_match(query, &rel.to_lowercase()) {
                    50
                } else {
                    continue;
                }
            } else if lname == query {
                100
            } else if lname.starts_with(query) {
                80
            } else if lname.contains(query) {
                60
            } else if rel.to_lowercase().contains(query) {
                30
            } else {
                continue;
            };
            let size = if is_dir {
                0
            } else {
                entry.metadata().map(|m| m.len()).unwrap_or(0)
            };
            out.push((
                score,
                json::o(vec![
                    ("path", json::s(&rel)),
                    ("type", json::s(type_name)),
                    ("size", json::n(size as f64)),
                ]),
            ));
        }
    }
}

/// Case-sensitive `*` / `?` wildcard match (callers lower-case both sides for a case-insensitive one).
pub fn glob_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let (mut star, mut mark) = (None::<usize>, 0usize);
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ti;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ti = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

/// `1.4 KiB` style size, as AFS prints it.
pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut v = bytes as f64;
    let mut u = 0;
    while v >= 1024.0 && u < UNITS.len() - 1 {
        v /= 1024.0;
        u += 1;
    }
    if u == 0 {
        format!("{bytes} B")
    } else {
        format!("{v:.1} {}", UNITS[u])
    }
}

/// Options of [`build_tree`] (`afs tree`: `--depth`, `--all`, `--dirs-only`).
#[derive(Clone, Copy)]
pub struct TreeOpts {
    pub depth: usize,
    pub all: bool,
    pub dirs_only: bool,
}

impl Default for TreeOpts {
    fn default() -> Self {
        TreeOpts { depth: 4, all: false, dirs_only: false }
    }
}

/// One row of a directory tree: `prefix` is the box-drawing guide (`│  ├─ `), `last` marks the final sibling.
pub struct TreeLine {
    pub path: PathBuf,
    pub name: String,
    pub prefix: String,
    pub depth: usize,
    pub is_dir: bool,
    pub last: bool,
    /// File size, or a directory's recursive total.
    pub size: u64,
}

pub struct TreeStats {
    pub directories: usize,
    pub files: usize,
    pub size: u64,
    pub truncated: bool,
}

const TREE_MAX_ROWS: usize = 2000;

fn skipped(name: &str, all: bool) -> bool {
    !all && (name.starts_with('.') || name == "node_modules" || name == "target")
}

/// Directory tree of `root` (AFS `tree`): directories first, then names case-insensitively, with box-drawing
/// guides, per-entry sizes (directories are totals), and directory / file / byte totals. Capped at 2000 rows.
/// One pass: each directory's size is the sum its own walk returns, including levels below the depth limit.
pub fn build_tree(root: &Path, opts: TreeOpts) -> (Vec<TreeLine>, TreeStats) {
    let mut lines = Vec::new();
    let mut stats = TreeStats { directories: 0, files: 0, size: 0, truncated: false };

    /// Walks `dir`, pushing rows while `show` is set, and returns the total size of the files below it.
    fn walk(
        dir: &Path,
        prefix: &str,
        depth: usize,
        opts: TreeOpts,
        show: bool,
        lines: &mut Vec<TreeLine>,
        stats: &mut TreeStats,
    ) -> u64 {
        let Ok(rd) = std::fs::read_dir(dir) else { return 0 };
        let mut items: Vec<(String, PathBuf, bool, u64)> = rd
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                if skipped(&name, opts.all) {
                    return None;
                }
                let is_dir = e.file_type().ok()?.is_dir();
                let size = if is_dir { 0 } else { e.metadata().map(|m| m.len()).unwrap_or(0) };
                Some((name, e.path(), is_dir, size))
            })
            .collect();
        items.sort_by(|a, b| {
            b.2.cmp(&a.2)
                .then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase()))
        });
        let visible: Vec<usize> = (0..items.len())
            .filter(|&i| items[i].2 || !opts.dirs_only)
            .collect();
        let mut total = 0;
        for (index, (name, path, is_dir, size)) in items.into_iter().enumerate() {
            let position = visible.iter().position(|&v| v == index);
            let shown = show && position.is_some() && depth < opts.depth && !stats.truncated;
            if shown && lines.len() >= TREE_MAX_ROWS {
                stats.truncated = true;
            }
            let shown = shown && !stats.truncated;
            let last = position.is_some_and(|p| p + 1 == visible.len());
            let row = shown.then(|| {
                lines.push(TreeLine {
                    path: path.clone(),
                    name,
                    prefix: format!("{prefix}{}", if last { "└─ " } else { "├─ " }),
                    depth: depth + 1,
                    is_dir,
                    last,
                    size,
                });
                lines.len() - 1
            });
            if is_dir {
                if shown {
                    stats.directories += 1;
                }
                let child = format!("{prefix}{}", if last { "   " } else { "│  " });
                let sub = walk(&path, &child, depth + 1, opts, shown, lines, stats);
                if let Some(row) = row {
                    lines[row].size = sub;
                }
                total += sub;
            } else {
                if shown {
                    stats.files += 1;
                    stats.size += size;
                }
                total += size;
            }
        }
        total
    }
    walk(root, "", 0, opts, true, &mut lines, &mut stats);
    (lines, stats)
}

/// Plain-text rendering of [`build_tree`] (for the `list` tool and `fs.tree`'s `text`).
pub fn render_tree(root: &Path, opts: TreeOpts, sizes: bool) -> String {
    let (lines, stats) = build_tree(root, opts);
    let title = root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| root.display().to_string());
    let mut out = format!("{title}/\n");
    for l in &lines {
        out.push_str(&l.prefix);
        out.push_str(&l.name);
        if l.is_dir {
            out.push('/');
        }
        if sizes {
            out.push_str(&format!("  [{}]", human_size(l.size)));
        }
        out.push('\n');
    }
    out.push_str(&format!(
        "\n{} director{}, {} file{}, {}{}",
        stats.directories,
        if stats.directories == 1 { "y" } else { "ies" },
        stats.files,
        if stats.files == 1 { "" } else { "s" },
        human_size(stats.size),
        if stats.truncated { " (truncated)" } else { "" },
    ));
    out
}

/// fs.tree: `?path=&depth=&all=&dirsOnly=` -> rows with guides, sizes and totals.
fn handle_tree(state: &Arc<AppState>, req: &Request) -> Response {
    let dir_ref = location::request_ref(req);
    let dir = match location::resolve(&dir_ref) {
        Ok(d) => d,
        Err(r) => return r,
    };
    let target = match req.query.get("path") {
        Some(p) if !p.is_empty() => resolve_path(dir.to_str().unwrap_or("."), p),
        _ => dir.clone(),
    };
    // like fs.read, the tree stays inside the location: no absolute paths, no `..`
    if let Some(p) = req.query.get("path") {
        if p.starts_with('/') || Path::new(p).components().any(|c| matches!(c, std::path::Component::ParentDir)) {
            return file_not_found(p);
        }
    }
    if !target.is_dir() {
        return file_not_found(&target.to_string_lossy());
    }
    let flag = |k: &str| req.query.get(k).map(|v| v == "true" || v == "1").unwrap_or(false);
    let opts = TreeOpts {
        depth: req
            .query
            .get("depth")
            .and_then(|d| d.parse::<usize>().ok())
            .unwrap_or(4)
            .clamp(1, 16),
        all: flag("all"),
        dirs_only: flag("dirsOnly"),
    };
    let base = dir.to_string_lossy().into_owned();
    let (lines, stats) = build_tree(&target, opts);
    let entries: Vec<J> = lines
        .iter()
        .map(|l| {
            let rel = l
                .path
                .strip_prefix(&base)
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|_| l.path.to_string_lossy().into_owned());
            json::o(vec![
                ("path", json::s(rel.trim_start_matches('/'))),
                ("name", json::s(&l.name)),
                ("type", json::s(if l.is_dir { "directory" } else { "file" })),
                ("depth", json::n(l.depth as f64)),
                ("last", json::b(l.last)),
                ("prefix", json::s(&l.prefix)),
                ("size", json::n(l.size as f64)),
            ])
        })
        .collect();
    crate::location::response(
        &base,
        json::o(vec![
            ("entries", J::Arr(entries)),
            ("directories", json::n(stats.directories as f64)),
            ("files", json::n(stats.files as f64)),
            ("size", json::n(stats.size as f64)),
            ("truncated", json::b(stats.truncated)),
            ("text", json::s(render_tree(&target, opts, true))),
        ]),
    )
}

/// fs.write: raw body -> file (absolute or location-relative), parent dirs
/// created. `{path: <resolved absolute>}`.
fn handle_write(state: &Arc<AppState>, req: &Request) -> Response {
    let dir_ref = location::request_ref(req);
    let dir = match location::resolve(&dir_ref) {
        Ok(d) => d,
        Err(r) => return r,
    };
    let rel = match req
        .query
        .get("path")
        .cloned()
        .or_else(|| req.header("x-romacode-path").map(|x| x.to_string()))
    {
        Some(p) if !p.is_empty() => p.clone(),
        _ => {
            return crate::middleware::schema_error::invalid_request(
                "path is required",
                Some("path"),
            )
        }
    };
    let full = resolve_path(dir.to_str().unwrap_or("."), &rel);
    if let Some(parent) = full.parent() {
        if let Err(e) = std::fs::create_dir_all(parent) {
            return service_unavailable("filesystem");
        }
    }
    match std::fs::write(&full, &req.body) {
        Ok(_) => {}
        Err(_) => return service_unavailable("filesystem"),
    }
    crate::location::response(
        &dir_ref.directory,
        json::o(vec![("path", json::s(&full.to_string_lossy()))]),
    )
}

/// fs.watch: register the path (24h TTL, `filesystem.changed` events);
/// non-local or filewatcher-disabled environments -> 503 "filewatcher".
fn handle_watch(state: &Arc<AppState>, req: &Request) -> Response {
    let dir_ref = location::request_ref(req);
    let dir = match location::resolve(&dir_ref) {
        Ok(d) => d,
        Err(r) => return r,
    };
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let rel = body
        .get("path")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if rel.is_empty() {
        return crate::middleware::schema_error::invalid_request("path is required", Some("path"));
    }
    if let Some(false) = state.options.fs_filewatcher {
        return service_unavailable("filewatcher");
    }
    let full = resolve_path(dir.to_str().unwrap_or("."), &rel);
    if full.is_absolute() && rel.starts_with('/') {
        // read-confinement: absolute paths are not allowed in watch
        return file_not_found(&rel);
    }
    if !full.exists() {
        return file_not_found(&rel);
    }
    let mut data = state.store.data.lock().unwrap();
    data.watches.insert(
        full.to_string_lossy().into_owned(),
        json::now_ms() + WATCH_TTL_MS,
    );
    drop(data);
    state.store.save();
    crate::location::response(
        &dir_ref.directory,
        json::o(vec![("path", json::s(&full.to_string_lossy()))]),
    )
}

fn handle_unwatch(state: &Arc<AppState>, req: &Request) -> Response {
    let dir_ref = location::request_ref(req);
    if let Err(r) = location::resolve(&dir_ref) {
        return r;
    }
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let rel = body
        .get("path")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let full = resolve_path(&dir_ref.directory, &rel);
    let mut data = state.store.data.lock().unwrap();
    data.watches.remove(&full.to_string_lossy().into_owned());
    drop(data);
    state.store.save();
    // no-op for non-local environments by contract
    Response::empty(204)
}

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    match op {
        "fs.read" => {
            let raw = params
                .iter()
                .find(|(k, _)| k == "path")
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            handle_read(state, req, &raw)
        }
        "fs.list" => handle_list(state, req),
        "fs.find" => handle_find(state, req),
        "fs.tree" => handle_tree(state, req),
        "fs.write" => handle_write(state, req),
        "fs.watch" => handle_watch(state, req),
        "fs.unwatch" => handle_unwatch(state, req),
        _ => Response::empty(404),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glob_matches_wildcards() {
        assert!(glob_match("*.rs", "main.rs"));
        assert!(glob_match("m?in.*", "main.rs"));
        assert!(glob_match("src/*/mod.rs", "src/a/mod.rs"));
        assert!(!glob_match("*.rs", "main.rc"));
        assert!(glob_match("*", ""));
    }

    #[test]
    fn human_sizes() {
        assert_eq!(human_size(12), "12 B");
        assert_eq!(human_size(1536), "1.5 KiB");
    }

    #[test]
    fn tree_orders_dirs_first_with_totals() {
        let root = std::env::temp_dir().join(format!("romacode-tree-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("b/inner")).unwrap();
        std::fs::create_dir_all(root.join("node_modules")).unwrap();
        std::fs::write(root.join("a.txt"), "12345").unwrap();
        std::fs::write(root.join("b/inner/x.rs"), "123").unwrap();
        std::fs::write(root.join(".hidden"), "z").unwrap();
        let (lines, stats) = build_tree(&root, TreeOpts::default());
        let names: Vec<&str> = lines.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(names, ["b", "inner", "x.rs", "a.txt"]);
        assert_eq!((stats.directories, stats.files, stats.size), (2, 2, 8));
        assert_eq!(lines[0].size, 3);
        assert!(lines[0].prefix.ends_with("├─ ") && lines[3].prefix.ends_with("└─ "));
        let text = render_tree(&root, TreeOpts { depth: 1, ..TreeOpts::default() }, false);
        assert!(text.contains("├─ b/") && text.contains("1 directory, 1 file"));
        // a directory's total includes what lies below the depth limit, in one pass
        let (shallow, _) = build_tree(&root, TreeOpts { depth: 1, ..TreeOpts::default() });
        assert_eq!(shallow.iter().find(|l| l.name == "b").map(|l| l.size), Some(3));
        let _ = std::fs::remove_dir_all(&root);
    }
}
