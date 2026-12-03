//! Rust counterpart of the TypeScript module `romacode/packages/util/src/fs-util.ts`.
//!
//! Original imports:
//!   import path, { dirname, join, type PlatformPath } from "path"
//!   import { realpathSync } from "fs"
//!   import { lookup } from "mime-types"
//!   import { Context, Effect, FileSystem, Layer, Schema } from "effect"
//!   import type { PlatformError } from "effect/PlatformError"
//!   import { Glob } from "./glob.js"
//!   import { makeGlobalNode } from "./effect/app-node.js"
//!   import { filesystem } from "./effect/app-node-platform.js"
//!   import { sameDirectory } from "./path.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::fs;
use std::path::{Path as StdPath, PathBuf};

pub mod FSUtil {
    use super::*;

    /// `FSUtil.FileSystemError` - tagged error with the failing method.
    #[derive(Debug, Clone, Default, PartialEq)]
    pub struct FileSystemError {
        pub method: String,
        pub cause: Option<String>,
    }

    impl FileSystemError {
        pub fn message(&self) -> String {
            let detail = self.cause.clone().unwrap_or_default();
            if detail.is_empty() {
                format!("Filesystem operation failed: {}", self.method)
            } else {
                format!("Filesystem operation failed: {}: {}", self.method, detail)
            }
        }
    }

    impl std::fmt::Display for FileSystemError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "{}", self.message())
        }
    }

    /// `FSUtil.Error` - platform or filesystem error.
    #[derive(Debug, Clone, PartialEq)]
    pub enum Error {
        Platform(String),
        FileSystem(FileSystemError),
    }

    impl std::fmt::Display for Error {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                Error::Platform(message) => write!(f, "{}", message),
                Error::FileSystem(error) => write!(f, "{}", error.message()),
            }
        }
    }

    /// `FSUtil.UpOptions`.
    #[derive(Debug, Clone, Default, PartialEq)]
    pub struct UpOptions {
        pub targets: Vec<String>,
        pub start: String,
        pub stop: Option<String>,
        /// "all" | "first".
        pub mode: Option<String>,
        /// Only match regular files or directories (following symlinks). By
        /// default any existing path matches.
        pub r#type: Option<String>,
    }

    // -------------------------------------------------------------------
    // Opaque JSON stand-in plus a minimal serializer for writeJson.
    // -------------------------------------------------------------------

    #[derive(Debug, Clone, Default, PartialEq)]
    pub enum JsonValue {
        #[default]
        Null,
        Bool(bool),
        Number(f64),
        String(String),
        Array(Vec<JsonValue>),
        Object(Vec<(String, JsonValue)>),
    }

    fn json_escape(value: &str) -> String {
        let mut out = String::with_capacity(value.len());
        for ch in value.chars() {
            match ch {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
                c => out.push(c),
            }
        }
        out
    }

    fn json_stringify(value: &JsonValue) -> String {
        match value {
            JsonValue::Null => "null".to_string(),
            JsonValue::Bool(b) => b.to_string(),
            JsonValue::Number(n) => {
                if n.fract() == 0.0 && n.abs() < 1e15 {
                    format!("{}", *n as i64)
                } else {
                    format!("{}", n)
                }
            }
            JsonValue::String(s) => format!("\"{}\"", json_escape(s)),
            JsonValue::Array(items) => {
                let inner: Vec<String> = items.iter().map(json_stringify).collect();
                format!("[{}]", inner.join(", "))
            }
            JsonValue::Object(entries) => {
                let inner: Vec<String> = entries
                    .iter()
                    .map(|(k, v)| format!("\"{}\": {}", json_escape(k), json_stringify(v)))
                    .collect();
                format!("{{{}}}", inner.join(", "))
            }
        }
    }

    // -------------------------------------------------------------------
    // Core filesystem operations (Effect FileSystem -> std::fs)
    // -------------------------------------------------------------------

    /// `existsSafe` - existence check that never errors.
    pub fn existsSafe(path: &str) -> bool {
        StdPath::new(path).exists()
    }

    /// `readFileStringSafe` - `None` on NotFound or access-denied reads.
    pub fn readFileStringSafe(path: &str) -> Result<Option<String>, Error> {
        match fs::read_to_string(path) {
            Ok(text) => Ok(Some(text)),
            Err(cause) => {
                if cause.kind() == std::io::ErrorKind::NotFound || isAccessDenied(&cause) {
                    Ok(None)
                } else {
                    Err(Error::FileSystem(FileSystemError {
                        method: "readFileString".to_string(),
                        cause: Some(cause.to_string()),
                    }))
                }
            }
        }
    }

    /// `isDir`.
    pub fn isDir(path: &str) -> bool {
        StdPath::new(path).is_dir()
    }

    /// `isFile`.
    pub fn isFile(path: &str) -> bool {
        StdPath::new(path).is_file()
    }

    /// `resolve` - absolute path, canonicalized when the target exists.
    /// Sandboxes deny reads outside granted paths; canonicalize what we can see.
    pub fn resolve(input: &str) -> String {
        let resolved = absolute(&windows_path(input));
        match fs::canonicalize(&resolved) {
            Ok(real) => real.to_string_lossy().into_owned(),
            Err(_) => resolved.to_string_lossy().into_owned(),
        }
    }

    /// `readJson`.
    pub fn readJson(path: &str) -> Result<JsonValue, Error> {
        let text = fs::read_to_string(path).map_err(|cause| {
            Error::FileSystem(FileSystemError {
                method: "readJson".to_string(),
                cause: Some(cause.to_string()),
            })
        })?;
        super::parse_json(&text)
            .ok_or_else(|| {
                Error::FileSystem(FileSystemError {
                    method: "readJson".to_string(),
                    cause: Some("invalid JSON".to_string()),
                })
            })
    }

    /// `writeJson` - pretty-printed with two-space indentation.
    pub fn writeJson(path: &str, data: &JsonValue) -> Result<(), Error> {
        let content = format!("{}\n", json_stringify_pretty(data, 0));
        fs::write(path, content).map_err(|cause| {
            Error::FileSystem(FileSystemError {
                method: "writeJson".to_string(),
                cause: Some(cause.to_string()),
            })
        })
    }

    fn json_stringify_pretty(value: &JsonValue, indent: usize) -> String {
        let pad = "  ".repeat(indent);
        let pad_inner = "  ".repeat(indent + 1);
        match value {
            JsonValue::Object(entries) if !entries.is_empty() => {
                let inner: Vec<String> = entries
                    .iter()
                    .map(|(k, v)| format!("{}\"{}\": {}", pad_inner, json_escape(k), json_stringify_pretty(v, indent + 1)))
                    .collect();
                format!("{{\n{}\n{}}}", inner.join(",\n"), pad)
            }
            JsonValue::Array(items) if !items.is_empty() => {
                let inner: Vec<String> = items
                    .iter()
                    .map(|v| format!("{}{}", pad_inner, json_stringify_pretty(v, indent + 1)))
                    .collect();
                format!("[\n{}\n{}]", inner.join(",\n"), pad)
            }
            other => json_stringify(other),
        }
    }

    /// `ensureDir` - recursive mkdir; an existing directory is fine.
    pub fn ensureDir(path: &str) -> Result<(), Error> {
        match fs::create_dir_all(path) {
            Ok(()) => Ok(()),
            Err(cause) => {
                if StdPath::new(path).is_dir() {
                    Ok(())
                } else {
                    Err(Error::FileSystem(FileSystemError {
                        method: "makeDirectory".to_string(),
                        cause: Some(cause.to_string()),
                    }))
                }
            }
        }
    }

    /// `writeWithDirs` - write text or bytes, creating parent directories on
    /// a NotFound failure.
    pub fn writeWithDirs(path: &str, content: &WriteContent, mode: Option<u32>) -> Result<(), Error> {
        let write = |p: &str| -> std::io::Result<()> {
            match content {
                WriteContent::Text(text) => fs::write(p, text),
                WriteContent::Bytes(bytes) => fs::write(p, bytes),
            }
        };
        match write(path) {
            Ok(()) => {}
            Err(cause) if cause.kind() == std::io::ErrorKind::NotFound => {
                if let Some(parent) = dirname(path) {
                    ensureDir(&parent)?;
                }
                write(path).map_err(|cause| {
                    Error::FileSystem(FileSystemError {
                        method: "writeFile".to_string(),
                        cause: Some(cause.to_string()),
                    })
                })?;
            }
            Err(cause) => {
                return Err(Error::FileSystem(FileSystemError {
                    method: "writeFile".to_string(),
                    cause: Some(cause.to_string()),
                }));
            }
        }
        if let Some(mode) = mode {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = fs::set_permissions(path, fs::Permissions::from_mode(mode));
            }
            #[cfg(not(unix))]
            {
                let _ = mode;
            }
        }
        Ok(())
    }

    pub enum WriteContent {
        Text(String),
        Bytes(Vec<u8>),
    }

    /// `scan(pattern, options)` - glob files under a directory. The std-only
    /// mirror implements the common `*` / `?` wildcards per segment.
    pub fn scan(pattern: &str, cwd: Option<&str>) -> Result<Vec<String>, Error> {
        let root = cwd.unwrap_or(".");
        let (dir_part, file_part) = match pattern.rfind('/') {
            Some(idx) => (&pattern[..idx], &pattern[idx + 1..]),
            None => ("", pattern),
        };
        let base: PathBuf = if dir_part.is_empty() {
            PathBuf::from(root)
        } else {
            StdPath::new(root).join(dir_part)
        };
        let mut result = Vec::new();
        collect_files(&base, &mut result).map_err(|cause| {
            Error::FileSystem(FileSystemError {
                method: "glob".to_string(),
                cause: Some(cause.to_string()),
            })
        })?;
        Ok(result
            .into_iter()
            .filter(|path| glob_match(file_part, &super::filename_of(path)))
            .map(|path| path.to_string_lossy().into_owned())
            .collect())
    }

    fn collect_files(dir: &StdPath, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                collect_files(&path, out)?;
            } else {
                out.push(path);
            }
        }
        Ok(())
    }

    /// `globMatch(pattern, filepath)` - `*` and `?` wildcards per path segment.
    pub fn globMatch(pattern: &str, filepath: &str) -> bool {
        glob_match(pattern, filepath)
    }

    /// `up(options)` / `findUp(target, start, stop)` - walk from `start`
    /// toward the root collecting matches, stopping at `stop`.
    pub fn up(options: &UpOptions) -> Result<Vec<String>, Error> {
        let mut result: Vec<String> = Vec::new();
        let mut current = options.start.clone();
        loop {
            for target in &options.targets {
                let search = join(&current, target);
                let found = match options.r#type.as_deref() {
                    Some("file") => isFile(&search),
                    Some("directory") => isDir(&search),
                    _ => existsSafe(&search),
                };
                if found {
                    result.push(search.clone());
                    if options.mode.as_deref() == Some("first") {
                        return Ok(result);
                    }
                }
            }
            if let Some(stop) = &options.stop {
                if super::same_directory(stop, &current) {
                    break;
                }
            }
            let parent = match dirname(&current) {
                Some(parent) => parent,
                None => break,
            };
            if parent == current {
                break;
            }
            current = parent;
        }
        Ok(result)
    }

    pub fn findUp(target: &str, start: &str, stop: Option<&str>) -> Result<Vec<String>, Error> {
        up(&UpOptions {
            targets: vec![target.to_string()],
            start: start.to_string(),
            stop: stop.map(|s| s.to_string()),
            mode: None,
            r#type: None,
        })
    }

    /// `globUp(pattern, start, stop)` - scan each ancestor directory.
    pub fn globUp(pattern: &str, start: &str, stop: Option<&str>) -> Result<Vec<String>, Error> {
        let mut result: Vec<String> = Vec::new();
        let mut current = start.to_string();
        loop {
            if let Ok(matches) = scan(pattern, Some(&current)) {
                result.extend(matches);
            }
            if let Some(stop) = stop {
                if super::same_directory(stop, &current) {
                    break;
                }
            }
            let parent = match dirname(&current) {
                Some(parent) => parent,
                None => break,
            };
            if parent == current {
                break;
            }
            current = parent;
        }
        Ok(result)
    }

    // -------------------------------------------------------------------
    // Error classification and pure helpers
    // -------------------------------------------------------------------

    /// Access-denied detection: platform denied bits and `EPERM`-style OS
    /// errors surface here (macOS sandbox denials report as unknown with an
    /// `EPERM` cause).
    pub fn isAccessDenied(error: &std::io::Error) -> bool {
        matches!(
            error.raw_os_error(),
            Some(libc_eperm()) | Some(libc_eacces())
        )
    }

    fn libc_eperm() -> i32 {
        1 // EPERM
    }

    fn libc_eacces() -> i32 {
        13 // EACCES
    }

    /// `mimeType(p)` - extension lookup with the octet-stream default.
    pub fn mimeType(p: &str) -> String {
        let ext = StdPath::new(p)
            .extension()
            .map(|e| e.to_string_lossy().into_owned())
            .unwrap_or_default()
            .to_lowercase();
        match ext.as_str() {
            "css" => "text/css",
            "gif" => "image/gif",
            "htm" | "html" => "text/html",
            "jpeg" | "jpg" => "image/jpeg",
            "js" | "mjs" => "text/javascript",
            "json" => "application/json",
            "md" | "markdown" => "text/markdown",
            "pdf" => "application/pdf",
            "png" => "image/png",
            "svg" => "image/svg+xml",
            "txt" => "text/plain",
            "webp" => "image/webp",
            "xml" => "application/xml",
            "yaml" | "yml" => "application/yaml",
            "zip" => "application/zip",
            "mp3" => "audio/mpeg",
            "mp4" => "video/mp4",
            "wav" => "audio/wav",
            _ => "application/octet-stream",
        }
        .to_string()
    }

    /// `normalizePath` - canonicalize case on Windows; identity elsewhere.
    pub fn normalizePath(p: &str) -> String {
        let resolved = absolute(&windows_path(p));
        match fs::canonicalize(&resolved) {
            Ok(real) => real.to_string_lossy().into_owned(),
            Err(_) => resolved.to_string_lossy().into_owned(),
        }
    }

    /// `resolve(p)` - absolute + canonical, falling back to normalization for
    /// ENOENT / ENOTDIR / EPERM / EACCES.
    pub fn resolveSync(p: &str) -> String {
        let resolved = absolute(&windows_path(p));
        match fs::canonicalize(&resolved) {
            Ok(real) => normalizePath(&real.to_string_lossy()),
            Err(cause) => {
                match cause.raw_os_error() {
                    Some(2) | Some(20) | Some(1) | Some(13) => normalizePath(&resolved.to_string_lossy()),
                    _ => normalizePath(&resolved.to_string_lossy()),
                }
            }
        }
    }

    /// `windowsPath(p)` - rewrite POSIX-style drive mounts (`/c/...`,
    /// `/cygdrive/c/...`, `/mnt/c/...`) to `C:/...` on Windows.
    pub fn windowsPath(p: &str) -> String {
        if !cfg!(target_os = "windows") {
            return p.to_string();
        }
        let rewrites = [
            (0, 3), // "/x" -> "X:/"
        ];
        let _ = rewrites;
        let mut out = p.to_string();
        for prefix in ["/cygdrive/", "/mnt/"] {
            if let Some(rest) = out.strip_prefix(prefix) {
                let mut chars = rest.chars();
                if let Some(drive) = chars.next() {
                    if drive.is_ascii_alphabetic() {
                        let tail = chars.as_str();
                        let tail = tail.strip_prefix('/').unwrap_or(tail);
                        out = format!("{}:/{}", drive.to_ascii_uppercase(), tail);
                        return out;
                    }
                }
            }
        }
        if out.len() >= 2 && out.starts_with('/') {
            let drive = out.chars().nth(1).unwrap();
            if drive.is_ascii_alphabetic() {
                let tail = &out[2..];
                let tail = tail.strip_prefix('/').unwrap_or(tail);
                out = format!("{}:/{}", drive.to_ascii_uppercase(), tail);
            }
        }
        out
    }

    /// Directories ignored by scans and watchers.
    pub const IGNORED_DIRECTORIES: &[&str] = &["node_modules", ".git", ".venv", "venv", "__pycache__"];

    /// `ignoreGlobs` - the ignored directories plus a recursive glob.
    pub fn ignoreGlobs() -> Vec<String> {
        let mut out: Vec<String> = IGNORED_DIRECTORIES.iter().map(|d| d.to_string()).collect();
        out.push(format!("**/{{{}}}/**", IGNORED_DIRECTORIES.join(",")));
        out
    }

    /// `overlaps(a, b)` - either path contains the other.
    pub fn overlaps(a: &str, b: &str) -> bool {
        contains(a, b) || contains(b, a)
    }

    /// `contains(parent, child)` - `child` is `parent` or inside it.
    pub fn contains(parent: &str, child: &str) -> bool {
        let parent_key = super::comparable_path(parent);
        let child_key = super::comparable_path(child);
        let prefix = if parent_key.ends_with('/') {
            parent_key.clone()
        } else {
            format!("{}/", parent_key)
        };
        child_key == parent_key || child_key.starts_with(&prefix)
    }
}

// ---------------------------------------------------------------------------
// File-private helpers shared across the FSUtil namespace
// ---------------------------------------------------------------------------

fn absolute(input: &str) -> PathBuf {
    let path = StdPath::new(input);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")).join(path)
    }
}

fn dirname(path: &str) -> Option<String> {
    let trimmed = path.trim_end_matches(['/', '\\']);
    let parent = StdPath::new(trimmed).parent()?;
    if parent.as_os_str().is_empty() {
        None
    } else {
        Some(parent.to_string_lossy().into_owned())
    }
}

fn join(base: &str, rest: &str) -> String {
    StdPath::new(base).join(rest).to_string_lossy().into_owned()
}

fn filename_of(path: &StdPath) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Minimal glob matcher supporting `*` (within a segment) and `?`.
fn glob_match(pattern: &str, value: &str) -> bool {
    fn match_inner(p: &[char], v: &[char]) -> bool {
        if p.is_empty() {
            return v.is_empty();
        }
        match p[0] {
            '*' => {
                for skip in 0..=v.len() {
                    if match_inner(&p[1..], &v[skip..]) {
                        return true;
                    }
                }
                false
            }
            '?' => !v.is_empty() && match_inner(&p[1..], &v[1..]),
            c => !v.is_empty() && v[0] == c && match_inner(&p[1..], &v[1..]),
        }
    }
    match_inner(&pattern.chars().collect::<Vec<_>>(), &value.chars().collect::<Vec<_>>())
}

/// `sameDirectory` from `./path.js`, re-exported for self-containment.
pub fn same_directory(a: &str, b: &str) -> bool {
    let key = |value: &str| -> String {
        let value = if value.chars().nth(1) == Some(':') || value.starts_with("\\\\") {
            value.replace('\\', "/")
        } else {
            value.to_string()
        };
        value.trim_end_matches('/').to_lowercase()
    };
    let (a, b) = (key(a), key(b));
    let prefix = format!("{}/", a);
    b == a || b.starts_with(&prefix)
}

fn comparable_path(value: &str) -> String {
    let value = if value.chars().nth(1) == Some(':') || value.starts_with("\\\\") {
        value.replace('\\', "/")
    } else {
        value.to_string()
    };
    value.trim_end_matches('/').to_string()
}

/// Minimal JSON parser for `readJson`.
pub fn parse_json(text: &str) -> Option<FSUtil::JsonValue> {
    let input: Vec<char> = text.chars().collect();
    let mut pos = 0usize;
    let value = parse_json_value(&input, &mut pos)?;
    skip_ws(&input, &mut pos);
    if pos == input.len() {
        Some(value)
    } else {
        None
    }
}

use FSUtil::JsonValue;

fn skip_ws(input: &[char], pos: &mut usize) {
    while *pos < input.len() && input[*pos].is_whitespace() {
        *pos += 1;
    }
}

fn parse_json_value(input: &[char], pos: &mut usize) -> Option<JsonValue> {
    skip_ws(input, pos);
    match input.get(*pos)? {
        '{' => {
            *pos += 1;
            let mut entries = Vec::new();
            skip_ws(input, pos);
            if input.get(*pos) == Some(&'}') {
                *pos += 1;
                return Some(JsonValue::Object(entries));
            }
            loop {
                skip_ws(input, pos);
                let key = match parse_json_value(input, pos)? {
                    JsonValue::String(s) => s,
                    _ => return None,
                };
                skip_ws(input, pos);
                if input.get(*pos) != Some(&':') {
                    return None;
                }
                *pos += 1;
                let value = parse_json_value(input, pos)?;
                entries.push((key, value));
                skip_ws(input, pos);
                match input.get(*pos) {
                    Some(',') => {
                        *pos += 1;
                    }
                    Some('}') => {
                        *pos += 1;
                        return Some(JsonValue::Object(entries));
                    }
                    _ => return None,
                }
            }
        }
        '[' => {
            *pos += 1;
            let mut items = Vec::new();
            skip_ws(input, pos);
            if input.get(*pos) == Some(&']') {
                *pos += 1;
                return Some(JsonValue::Array(items));
            }
            loop {
                let value = parse_json_value(input, pos)?;
                items.push(value);
                skip_ws(input, pos);
                match input.get(*pos) {
                    Some(',') => {
                        *pos += 1;
                    }
                    Some(']') => {
                        *pos += 1;
                        return Some(JsonValue::Array(items));
                    }
                    _ => return None,
                }
            }
        }
        '"' => {
            *pos += 1;
            let mut out = String::new();
            while let Some(&c) = input.get(*pos) {
                *pos += 1;
                match c {
                    '"' => return Some(JsonValue::String(out)),
                    '\\' => {
                        let esc = *input.get(*pos)?;
                        *pos += 1;
                        match esc {
                            'n' => out.push('\n'),
                            't' => out.push('\t'),
                            'r' => out.push('\r'),
                            '"' => out.push('"'),
                            '\\' => out.push('\\'),
                            '/' => out.push('/'),
                            'u' => {
                                let hex: String = input.get(*pos..*pos + 4)?.iter().collect();
                                *pos += 4;
                                let code = u32::from_str_radix(&hex, 16).ok()?;
                                out.push(char::from_u32(code)?);
                            }
                            _ => return None,
                        }
                    }
                    c => out.push(c),
                }
            }
            None
        }
        't' => {
            expect(input, pos, "true")?;
            Some(JsonValue::Bool(true))
        }
        'f' => {
            expect(input, pos, "false")?;
            Some(JsonValue::Bool(false))
        }
        'n' => {
            expect(input, pos, "null")?;
            Some(JsonValue::Null)
        }
        _ => {
            let start = *pos;
            while *pos < input.len()
                && (input[*pos].is_ascii_digit()
                    || matches!(input[*pos], '-' | '+' | '.' | 'e' | 'E'))
            {
                *pos += 1;
            }
            if start == *pos {
                return None;
            }
            let text: String = input[start..*pos].iter().collect();
            text.parse::<f64>().ok().map(JsonValue::Number)
        }
    }
}

fn expect(input: &[char], pos: &mut usize, word: &str) -> Option<()> {
    for c in word.chars() {
        if input.get(*pos) != Some(&c) {
            return None;
        }
        *pos += 1;
    }
    Some(())
}
