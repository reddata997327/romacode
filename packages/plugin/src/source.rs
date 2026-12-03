//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/source.ts`.
//!
// Original imports:
//   import { readFileSync, readdirSync } from "node:fs"
//   import { fileURLToPath, pathToFileURL } from "node:url"
//   import path from "node:path"
//   import { Hash } from "@romacode/util/hash"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::{BTreeSet, HashMap};
use std::path::Path;

/// Keep source fingerprints and import attempts together. Filesystem events
/// should reload changed local graphs, not repeat unchanged evaluations.
///
/// `watch(file)` in the original registers a watcher and resolves when the
/// watcher is armed; the port records the watched file and reports success.
pub type WatchFn<'a> = &'a mut dyn FnMut(&str) -> std::result::Result<(), String>;

/// Fingerprint of one tracked file or directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackedFile {
    pub digest: String,
    pub directory: bool,
}

/// The loaded plugin module snapshot: a version string and the module table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedSource {
    pub version: String,
    pub module: ModuleTable,
}

/// Opaque exports of a plugin entry module.
pub type ModuleTable = Vec<(String, String)>;

/// A cached source: the load result plus the files it depends on.
#[derive(Debug, Clone)]
pub struct Source {
    pub loaded: LoadedSource,
    pub files: HashMap<String, TrackedFile>,
}

/// The plugin-source registry returned by `createPluginSources(watch)`.
#[derive(Default)]
pub struct PluginSources<'w> {
    sources: HashMap<String, Source>,
    /// `prepareSource(...).dispose` callbacks, run once on `dispose()`.
    cleanups: Vec<Box<dyn FnMut() + 'w>>,
    /// Files registered for watching.
    watching: BTreeSet<String>,
}

impl<'w> PluginSources<'w> {
    /// `read(entrypoint)`: if every tracked file's digest is unchanged, return
    /// the cached load result; otherwise re-track files, prepare the source and
    /// cache the load attempt (unchanged failing modules must not repeat
    /// import-time effects on every filesystem notification).
    pub fn read(&mut self, entrypoint: &str, watch: WatchFn<'_>) -> std::result::Result<LoadedSource, String> {
        if let Some(previous) = self.sources.get(entrypoint) {
            let unchanged = previous
                .files
                .iter()
                .all(|(file, item)| *item == TrackedFile { digest: digest(file, item.directory), directory: item.directory });
            if unchanged {
                return Ok(previous.loaded.clone());
            }
        }

        let mut files: HashMap<String, TrackedFile> = HashMap::new();
        // track(fileURLToPath(entrypoint))
        let entry_path = file_url_to_path(entrypoint);
        track(&mut files, &mut self.watching, watch, &entry_path, false);
        // `prepareSource(entrypoint, track)` stand-in: the prepared source
        // carries a runtime version and loads the module table from disk.
        let prepared = prepare_source(&entry_path, &mut files, &mut self.watching, watch)?;
        let loaded = LoadedSource { version: prepared.version, module: prepared.module };
        // Cache the attempt before evaluating it.
        self.sources.insert(
            entrypoint.to_string(),
            Source { loaded: loaded.clone(), files },
        );
        Ok(loaded)
    }

    /// `dispose()`: run cleanups and drop all cached sources.
    pub fn dispose(&mut self) {
        for cleanup in self.cleanups.drain(..) {
            cleanup();
        }
        self.sources.clear();
    }
}

/// Prepared module returned by the `#plugin-source` import.
struct PreparedSource {
    version: String,
    module: ModuleTable,
    dispose: Option<Box<dyn FnMut()>>,
}

fn prepare_source<'w>(
    entry_path: &str,
    files: &mut HashMap<String, TrackedFile>,
    watching: &mut BTreeSet<String>,
    watch: WatchFn<'_>,
) -> std::result::Result<PreparedSource, String> {
    // Re-track every sibling source file in the entry's directory: the
    // TypeScript loader graph is flattened into a directory fingerprint here.
    if let Some(dir) = Path::new(entry_path).parent() {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().map(|e| e == "ts" || e == "js" || e == "mjs" || e == "cjs").unwrap_or(false) {
                    track(files, watching, watch, &path.to_string_lossy(), false);
                }
            }
        }
        // Directory digest participates too.
        if let Some(dir_str) = dir.to_str() {
            track(files, watching, watch, dir_str, true);
        }
    }
    let version = digest(entry_path, false);
    let mut module: ModuleTable = Vec::new();
    if let Ok(text) = std::fs::read_to_string(entry_path) {
        module.push(("source".to_string(), text));
    } else {
        return Err(format!("Cannot load plugin source: {entry_path}"));
    }
    Ok(PreparedSource { version, module, dispose: None })
}

/// `track(file, directory)`: fingerprint the file once and arm the watcher.
fn track(
    files: &mut HashMap<String, TrackedFile>,
    watching: &mut BTreeSet<String>,
    watch: WatchFn<'_>,
    file: &str,
    directory: bool,
) {
    if files.contains_key(file) {
        return;
    }
    files.insert(file.to_string(), TrackedFile { digest: digest(file, directory), directory });
    if watch(file).is_ok() {
        watching.insert(file.to_string());
    }
    // Watch setup can be interrupted while module evaluation is still pending;
    // errors are swallowed, as `void pending.catch(() => {})` does.
}

/// `digest(file, directory)`: sha256 over the sorted directory listing or the
/// file bytes; `"missing"` for unreadable paths. The port keeps the same
/// fallback and prefixes the payload so files and directories cannot collide.
fn digest(file: &str, directory: bool) -> String {
    if directory {
        if let Ok(entries) = std::fs::read_dir(file) {
            let mut names: Vec<String> = entries
                .flatten()
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect();
            names.sort();
            return format!("dir:{:016x}", fnv1a(&names.join("\u{0}")));
        }
        return "missing".to_string();
    }
    match std::fs::read(file) {
        Ok(bytes) => format!("file:{:016x}", fnv1a_bytes(&bytes)),
        Err(_) => "missing".to_string(),
    }
}

/// FNV-1a 64-bit hash, the std-only stand-in for `Hash.sha256`.
fn fnv1a(input: &str) -> u64 {
    fnv1a_bytes(input.as_bytes())
}
fn fnv1a_bytes(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in bytes {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

/// `localSource(spec, directory)`: resolve a plugin spec to a `file://` URL
/// when it is a local file, `./` or `../` path, or absolute path.
pub fn localSource(spec: &str, directory: &str) -> Option<String> {
    if let Some(rest) = spec.strip_prefix("file://") {
        return Some(format!("file://{rest}"));
    }
    if spec.starts_with("./") || spec.starts_with("../") || spec.starts_with('/') {
        return Some(path_to_file_url(&resolve(directory, spec)));
    }
    None
}

/// `fileURLToPath` stand-in.
fn file_url_to_path(url: &str) -> String {
    url.strip_prefix("file://").unwrap_or(url).to_string()
}

/// `pathToFileURL` stand-in.
fn path_to_file_url(path: &str) -> String {
    format!("file://{path}")
}

/// `path.resolve(directory, spec)` stand-in.
fn resolve(directory: &str, spec: &str) -> String {
    if spec.starts_with('/') {
        return spec.to_string();
    }
    let mut parts: Vec<&str> = directory.split('/').filter(|p| !p.is_empty() && *p != ".").collect();
    for part in spec.split('/') {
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
