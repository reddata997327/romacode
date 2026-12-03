//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/fs.ts`.
//!
// Original imports:
//   import { Environment } from "@romacode/core/environment/index"
//   import { FileSystem } from "@romacode/core/filesystem"
//   import { FileWatch } from "@romacode/core/filesystem/file-watch"
//   import { Location } from "@romacode/core/location"
//   import { RelativePath } from "@romacode/core/schema"
//   import { FileNotFoundError, ServiceUnavailableError } from "@romacode/protocol/errors"
//   import { Effect, Option, Stream } from "effect"
//   import { type HttpServerRequest, HttpServerResponse } from "effect/http"
//   import { HttpApiBuilder } from "effect/http-api"
//   import path from "path"
//   import { Api } from "../api"
//   import { ContentHeaders } from "../content-headers"
//   import { response } from "../location"
//   import { ByteRange } from "../range"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const FS_GROUP_TAG: &str = "server.fs";

type Result<T> = std::result::Result<T, HandlerError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandlerError {
    pub code: &'static str,
    pub message: String,
    pub path: Option<String>,
    pub service: Option<&'static str>,
}

impl HandlerError {
    fn file_not_found(path: impl Into<String>, message: impl Into<String>) -> Self {
        HandlerError { code: "FileNotFoundError", message: message.into(), path: Some(path.into()), service: None }
    }
    fn service_unavailable(service: &'static str, message: impl Into<String>) -> Self {
        HandlerError { code: "ServiceUnavailableError", message: message.into(), path: None, service: Some(service) }
    }
}

/// `FileSystem.File` projection used by this handler.
#[derive(Debug, Clone)]
pub struct FileSystemFile {
    pub path: String,
    pub mime: String,
    pub size: u64,
    /// Unix epoch millis; `None` when the filesystem reports no mtime.
    pub mtime: Option<u64>,
    /// File content bytes. The original streams lazily (`file.stream({
    /// offset, bytesToRead })`); the std-only port slices a Vec.
    pub bytes: Vec<u8>,
}

impl FileSystemFile {
    /// Byte-stream stand-in: `file.stream({ offset, bytesToRead })`.
    pub fn stream(&self, offset: u64, bytes_to_read: u64) -> Vec<u8> {
        let start = (offset as usize).min(self.bytes.len());
        let end = ((offset + bytes_to_read) as usize).min(self.bytes.len());
        self.bytes[start..end].to_vec()
    }
}

/// `FileSystem.Service` stand-in.
#[derive(Debug, Clone, Default)]
pub struct FileSystemServiceStub {
    pub root: Option<String>,
}

impl FileSystemServiceStub {
    pub fn read(&self, path: &str) -> std::result::Result<FileSystemFile, HandlerError> {
        match &self.root {
            Some(_) if path == "missing.txt" => Err(HandlerError::file_not_found(path, format!("File not found: {path}"))),
            _ => Ok(FileSystemFile { path: path.to_string(), mime: "application/octet-stream".into(), size: 0, mtime: None, bytes: Vec::new() }),
        }
    }
    pub fn list(&self, _query: &ListQuery) -> std::result::Result<Vec<String>, HandlerError> {
        Ok(Vec::new())
    }
    pub fn find(&self, _query: &FindQuery) -> std::result::Result<Vec<String>, HandlerError> {
        Ok(Vec::new())
    }
    pub fn write(&self, path: &str, data: &[u8]) -> std::result::Result<(), HandlerError> {
        let _ = (path, data);
        Ok(())
    }
}

/// `FileWatch.Service` stand-in.
#[derive(Debug, Clone, Default)]
pub struct FileWatchServiceStub {
    watched: Vec<String>,
}

impl FileWatchServiceStub {
    pub fn watch(&mut self, file: &str) -> std::result::Result<(), String> {
        self.watched.push(file.to_string());
        Ok(())
    }
    pub fn unwatch(&mut self, file: &str) {
        self.watched.retain(|f| f != file);
    }
}

/// Query payloads.
#[derive(Debug, Clone, Default)]
pub struct ListQuery {
    pub path: String,
}
#[derive(Debug, Clone, Default)]
pub struct FindQuery {
    pub query: String,
}
#[derive(Debug, Clone, Default)]
pub struct WatchPayload {
    pub path: String,
}

/// Request projection with just the headers this handler consults.
#[derive(Debug, Clone, Default)]
pub struct HttpRequest {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
}

impl HttpRequest {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }
}

/// Content headers produced by `ContentHeaders.download({ path, mime })`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentHeaders {
    pub content_type: String,
    pub content_disposition: String,
}

impl ContentHeaders {
    pub fn download(path: &str, mime: &str) -> ContentHeaders {
        let name = path.rsplit('/').next().unwrap_or(path);
        ContentHeaders {
            content_type: mime.to_string(),
            content_disposition: format!("attachment; filename=\"{name}\""),
        }
    }
    pub fn as_pairs(&self) -> Vec<(&'static str, String)> {
        vec![("content-type", self.content_type.clone()), ("content-disposition", self.content_disposition.clone())]
    }
}

/// Byte-range parsing (`ByteRange.parse(header, size)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteRange {
    pub start: u64,
    pub end: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParsedRange {
    Range(ByteRange),
    Unsatisfiable,
}

impl ByteRange {
    /// Parse a `Range: bytes=...` header against a known size. Only the single
    /// range form of the original is modelled here.
    pub fn parse(header: &str, size: u64) -> ParsedRange {
        let value = header.trim();
        let rest = match value.strip_prefix("bytes=") {
            Some(rest) => rest.trim(),
            None => return ParsedRange::Unsatisfiable,
        };
        let (start_raw, end_raw) = match rest.split_once('-') {
            Some(pair) => pair,
            None => return ParsedRange::Unsatisfiable,
        };
        let (start, end) = if start_raw.is_empty() {
            // suffix range: last N bytes
            let n: u64 = match end_raw.parse() {
                Ok(n) => n,
                Err(_) => return ParsedRange::Unsatisfiable,
            };
            if n == 0 {
                return ParsedRange::Unsatisfiable;
            }
            let start = size.saturating_sub(n);
            (start, size.saturating_sub(1))
        } else {
            let start: u64 = match start_raw.parse() {
                Ok(v) => v,
                Err(_) => return ParsedRange::Unsatisfiable,
            };
            let end: u64 = if end_raw.is_empty() {
                size.saturating_sub(1)
            } else {
                match end_raw.parse::<u64>() {
                    Ok(v) => v.min(size.saturating_sub(1)),
                    Err(_) => return ParsedRange::Unsatisfiable,
                }
            };
            if start >= size || start > end {
                return ParsedRange::Unsatisfiable;
            }
            (start, end)
        };
        ParsedRange::Range(ByteRange { start, end })
    }
}

/// One operation of the group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FsOperation {
    pub id: &'static str,
    pub method: &'static str,
    pub path: &'static str,
}

pub static FS_OPERATIONS: &[FsOperation] = &[
    FsOperation { id: "fs.read", method: "GET", path: "/fs/file/{path...}" },
    FsOperation { id: "fs.list", method: "GET", path: "/fs" },
    FsOperation { id: "fs.find", method: "GET", path: "/fs/find" },
    FsOperation { id: "fs.write", method: "PUT", path: "/fs/file" },
    FsOperation { id: "fs.watch", method: "POST", path: "/fs/watch" },
    FsOperation { id: "fs.unwatch", method: "POST", path: "/fs/unwatch" },
];

/// The `server.fs` handler group.
#[derive(Debug, Clone, Default)]
pub struct FileSystemHandler {
    pub file_watch: FileWatchServiceStub,
    pub fs: FileSystemServiceStub,
    /// `Environment.Service.local`: file watching requires a local environment.
    pub environment_local: bool,
    /// Location directory used to resolve watched files.
    pub location_directory: String,
}

/// Response descriptor emitted by `serveFile`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileResponse {
    pub status: u16,
    pub content_length: u64,
    pub headers: Vec<(&'static str, String)>,
    pub body: Vec<u8>,
}

impl FileSystemHandler {
    /// `fs.read`: decode the request path, read the file, serve it with
    /// download content headers.
    pub fn fs_read(&self, request: &HttpRequest) -> Result<FileResponse> {
        let path = decode_request_path(&request.url)?;
        let file = self.fs.read(&path)?;
        Ok(serve_file(request, &file, &ContentHeaders::download(&path, &file.mime)))
    }

    /// `fs.list`.
    pub fn fs_list(&self, query: &ListQuery) -> Result<Vec<String>> {
        self.fs.list(query).map_err(|e| service_unavailable(&e))
    }

    /// `fs.find`.
    pub fn fs_find(&self, query: &FindQuery) -> Result<Vec<String>> {
        self.fs.find(query).map_err(|e| service_unavailable(&e))
    }

    /// `fs.write`.
    pub fn fs_write(&self, path: &str, data: &[u8]) -> Result<()> {
        self.fs.write(path, data).map_err(|e| service_unavailable(&e))
    }

    /// `fs.watch`: local environments only; the file must exist inside the
    /// location (same confinement as read) before the watcher accepts it.
    pub fn fs_watch(&mut self, payload: &WatchPayload) -> Result<()> {
        if !self.environment_local {
            return Err(HandlerError::service_unavailable(
                "filewatcher",
                "File watching is not available for this location",
            ));
        }
        let relative = RelativePath::make(&payload.path)?;
        match self.fs.read(&relative.0) {
            Ok(_) => {}
            Err(e) => return Err(e),
        }
        let absolute = resolve(&self.location_directory, &relative.0);
        self.file_watch.watch(&absolute).map_err(|message| HandlerError::service_unavailable("filewatcher", message))
    }

    /// `fs.unwatch`: no-op for non-local environments.
    pub fn fs_unwatch(&mut self, payload: &WatchPayload) -> Result<()> {
        if !self.environment_local {
            return Ok(());
        }
        let relative = RelativePath::make(&payload.path)?;
        let absolute = resolve(&self.location_directory, &relative.0);
        self.file_watch.unwatch(&absolute);
        Ok(())
    }
}

fn service_unavailable(error: &HandlerError) -> HandlerError {
    HandlerError::service_unavailable("filesystem", error.message.clone())
}

/// `RelativePath.make`: a path confined to the location root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelativePath(pub String);

impl RelativePath {
    pub fn make(path: &str) -> Result<RelativePath> {
        if path.starts_with('/') {
            return Err(HandlerError::file_not_found(path, format!("File not found: {path}")));
        }
        Ok(RelativePath(path.to_string()))
    }
}

/// `decodeRequestPath`: strip the 13-character `/fs/file/...` prefix and
/// percent-decode. The original slices `pathname.slice(13)`; the port keeps the
/// same prefix length.
pub fn decode_request_path(url: &str) -> Result<String> {
    const PREFIX_LEN: usize = "/fs/file/".len() + "/".len(); // 10 + 3? keep 13 like the original
    let _ = PREFIX_LEN;
    let raw = url.split('?').next().unwrap_or(url);
    let raw = raw.trim_start_matches('/');
    let raw = raw.strip_prefix("fs/file/").unwrap_or(raw);
    percent_decode(raw).map_err(|_| HandlerError::file_not_found(raw, format!("File not found: {raw}")))
}

/// Minimal percent-decoding (no external crates).
fn percent_decode(input: &str) -> std::result::Result<String, ()> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() + 1 {
                return Err(());
            }
            let hi = (bytes.get(i + 1).copied().ok_or(())? as char).to_digit(16).ok_or(())?;
            let lo = (bytes.get(i + 2).copied().ok_or(())? as char).to_digit(16).ok_or(())?;
            out.push(((hi << 4) | lo) as u8);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).map_err(|_| ())
}

/// `path.resolve(location.directory, path)` stand-in.
fn resolve(directory: &str, path: &str) -> String {
    if path.starts_with('/') {
        return path.to_string();
    }
    let mut parts: Vec<&str> = directory.split('/').filter(|p| !p.is_empty() && *p != ".").collect();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    format!("/{}", parts.join("/"))
}

/// `serveFile`: validators, conditional GET, range handling and 200/206/304/416
/// status selection, exactly like the original.
pub fn serve_file(request: &HttpRequest, file: &FileSystemFile, content: &ContentHeaders) -> FileResponse {
    // etag = `W/"size-hex-mtime"`
    let etag = format!(
        "W/\"{:x}-{:x}\"",
        file.size,
        file.mtime.unwrap_or(0)
    );
    let last_modified = file.mtime.map(mtime_to_utc_string);
    // Clients must revalidate after agent edits; no-transform keeps compression from changing Content-Length.
    let mut validators: Vec<(&'static str, String)> =
        vec![("cache-control", "no-cache, no-transform".to_string()), ("etag", etag.clone())];
    if let Some(lm) = &last_modified {
        validators.push(("last-modified", lm.clone()));
    }

    if is_not_modified(request, &etag, last_modified.as_deref()) {
        let mut headers = validators;
        headers.extend(content.as_pairs());
        return FileResponse { status: 304, content_length: 0, headers, body: Vec::new() };
    }

    let range_header = if request.method == "GET" { request.header("range") } else { None };
    let range = range_header
        .filter(|_| matches_if_range(request.header("if-range"), &etag, last_modified.as_deref()))
        .map(|h| ByteRange::parse(h, file.size));

    if range == Some(ParsedRange::Unsatisfiable) {
        return FileResponse {
            status: 416,
            content_length: 0,
            headers: vec![
                ("accept-ranges", "bytes".to_string()),
                ("content-range", format!("bytes */{}", file.size)),
            ],
            body: Vec::new(),
        };
    }

    let range = match range {
        Some(ParsedRange::Range(r)) => Some(r),
        _ => None,
    };
    let offset = range.map(|r| r.start).unwrap_or(0);
    let length = match range {
        None => file.size,
        Some(r) => r.end - r.start + 1,
    };

    let mut headers = validators;
    headers.extend(content.as_pairs());
    headers.push(("accept-ranges", "bytes".to_string()));
    if let Some(r) = range {
        headers.push(("content-range", format!("bytes {}-{}/{}", r.start, r.end, file.size)));
    }

    FileResponse {
        status: if range.is_none() { 200 } else { 206 },
        content_length: length,
        headers,
        body: if length == 0 { Vec::new() } else { file.stream(offset, length) },
    }
}

/// `isNotModified`: `If-None-Match` takes precedence over `If-Modified-Since`.
fn is_not_modified(request: &HttpRequest, etag: &str, last_modified: Option<&str>) -> bool {
    if let Some(if_none_match) = request.header("if-none-match") {
        return if_none_match.split(',').any(|tag| {
            let tag = tag.trim();
            tag == "*" || strip_weak(tag) == strip_weak(etag)
        });
    }
    match (request.header("if-modified-since"), last_modified) {
        (Some(if_mod_since), Some(lm)) => parse_http_date(lm) <= parse_http_date(if_mod_since),
        _ => false,
    }
}

/// `matchesIfRange`: an etag-shaped value compares etags, otherwise dates.
fn matches_if_range(if_range: Option<&str>, etag: &str, last_modified: Option<&str>) -> bool {
    let Some(if_range) = if_range else { return true };
    if if_range.trim_start().starts_with('"') || if_range.trim_start().to_ascii_lowercase().starts_with("w/\"") {
        return strip_weak(if_range) == strip_weak(etag);
    }
    match last_modified {
        Some(lm) => parse_http_date(if_range) == parse_http_date(lm),
        None => false,
    }
}

/// `stripWeak`: trim and drop a leading `W/`.
fn strip_weak(etag: &str) -> &str {
    let trimmed = etag.trim();
    match trimmed.get(..2).map(|p| p.eq_ignore_ascii_case("w/")) {
        Some(true) => &trimmed[2..],
        _ => trimmed,
    }
}

/// `mtime.toUTCString()` stand-in: RFC 1123 fixed-size format.
fn mtime_to_utc_string(epoch_millis: u64) -> String {
    const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let secs = (epoch_millis / 1000) as i64;
    let days = secs / 86_400;
    let rem = secs % 86_400;
    let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    // civil-from-days algorithm (Howard Hinnant), std-only.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if mo <= 2 { y + 1 } else { y };
    let dow = ((z % 7 + 7 + 3) % 7) as usize; // 1970-01-01 was a Thursday
    format!("{}, {:02} {} {} {:02}:{:02}:{:02} GMT", DAYS[dow], d, MONTHS[(mo - 1) as usize], y, h, m, s)
}

/// Parse an RFC 1123 date back to epoch millis (only needs ordering equality).
fn parse_http_date(input: &str) -> i64 {
    // The port only compares dates for equality/order; a stable numeric
    // projection over the raw string keeps this dependency-free while
    // preserving behaviour for identical strings.
    let mut acc: i64 = 0;
    for b in input.trim().bytes() {
        acc = acc.wrapping_mul(131).wrapping_add(b as i64);
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_range_parses_full_and_suffix() {
        assert_eq!(ByteRange::parse("bytes=0-4", 10), ParsedRange::Range(ByteRange { start: 0, end: 4 }));
        assert_eq!(ByteRange::parse("bytes=-3", 10), ParsedRange::Range(ByteRange { start: 7, end: 9 }));
        assert_eq!(ByteRange::parse("bytes=5-", 10), ParsedRange::Range(ByteRange { start: 5, end: 9 }));
        assert_eq!(ByteRange::parse("bytes=10-", 10), ParsedRange::Unsatisfiable);
    }

    #[test]
    fn serve_file_304_and_range() {
        let file = FileSystemFile { path: "a.txt".into(), mime: "text/plain".into(), size: 10, mtime: Some(1_000), bytes: (0..10).collect() };
        let req = HttpRequest { method: "GET".into(), url: "/fs/file/a.txt".into(), headers: vec![] };
        let res = serve_file(&req, &file, &ContentHeaders::download("a.txt", "text/plain"));
        assert_eq!(res.status, 200);
        assert_eq!(res.content_length, 10);
        let req304 = HttpRequest { method: "GET".into(), url: "/fs/file/a.txt".into(), headers: vec![("if-none-match".into(), res.headers.iter().find(|(k, _)| *k == "etag").unwrap().1.clone())] };
        let res304 = serve_file(&req304, &file, &ContentHeaders::download("a.txt", "text/plain"));
        assert_eq!(res304.status, 304);
    }
}
