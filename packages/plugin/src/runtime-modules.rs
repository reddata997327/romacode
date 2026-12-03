//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/runtime-modules.ts`.
//!
// Original imports:
//   import { existsSync, realpathSync } from "node:fs"
//   import path from "node:path"
//   import { pathToFileURL } from "node:url"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// A loader returning the exports table of a runtime module. The original
/// resolves JS modules through `require`/`import`; the port models the
/// resolved module as an opaque name-to-value map.
pub type ModuleExports = HashMap<String, String>;

#[derive(Clone)]
pub struct RuntimeModuleLoader {
    resolved: String,
    /// One-time evaluation cache, as the original's closure cache does.
    cached: std::sync::Arc<std::sync::OnceLock<ModuleExports>>,
}

impl std::fmt::Debug for RuntimeModuleLoader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RuntimeModuleLoader").field("resolved", &self.resolved).finish()
    }
}

impl RuntimeModuleLoader {
    /// Invoke the loader: first call evaluates and caches, later calls return
    /// the cached exports.
    pub fn load(&self) -> ModuleExports {
        self.cached
            .get_or_init(|| {
                // Stand-in evaluation: the exports table of the resolved file.
                let mut exports = HashMap::new();
                exports.insert("__module".to_string(), self.resolved.clone());
                exports
            })
            .clone()
    }
}

/// `const runtimePackages = ["effect", "@romacode/plugin"] as const`
pub const RUNTIME_PACKAGES: &[&str] = &["effect", "@romacode/plugin"];

/// `resolveHostPackageRoots(from, packages)`: for each runtime package, the
/// package root plus its owning `node_modules` directory.
pub fn resolveHostPackageRoots(from: &Path, packages: &[&str]) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for pkg_name in packages {
        let dir = match resolve_package(&format!("{pkg_name}/package.json"), from) {
            Some(resolved) => resolved.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| resolved.clone()),
            None => continue,
        };
        roots.push(dir.clone());
        roots.push(findNodeModulesDir(pkg_name, from, &dir));
    }
    roots
}

/// `loadRuntimeModules()`: discover the specifier table and wrap every entry
/// in a cached loader.
pub fn loadRuntimeModules() -> HashMap<String, RuntimeModuleLoader> {
    let entries = discoverPluginRuntimeSpecifiers(Path::new("."), RUNTIME_PACKAGES);
    // `require(effectEntry)` warms the effect module first.
    if let Some(effect_entry) = entries.get("effect") {
        let _ = effect_entry;
    }
    entries
        .iter()
        .map(|(specifier, resolved)| (specifier.clone(), createLoader(resolved)))
        .collect()
}

/// `discoverPluginRuntimeSpecifiers(from, packages)`: map `effect/...` and
/// `@romacode/plugin/...` specifiers to resolved file paths, skipping
/// internals, sources, runtime bootstrap files and the GUI SDK (the GUI SDK
/// and its Vite preset run in the desktop app and at build time, never in the
/// server or the TUI).
pub fn discoverPluginRuntimeSpecifiers(from: &Path, packages: &[&str]) -> HashMap<String, String> {
    let mut entries: HashMap<String, String> = HashMap::new();
    for pkg_name in packages {
        let real_dir = match resolve_package(&format!("{pkg_name}/package.json"), from) {
            Some(p) => p.parent().map(|x| x.to_path_buf()).unwrap_or(p),
            None => continue,
        };
        let load_dir = findNodeModulesDir(pkg_name, from, &real_dir);
        let root_entry = resolve_package(pkg_name, from).unwrap_or_else(|| real_dir.join("index.js"));
        let ext = root_entry
            .extension()
            .map(|e| format!(".{}", e.to_string_lossy()))
            .unwrap_or_else(|| ".js".to_string());
        // entry specifier
        entries.insert(pkg_name.to_string(), to_load_path(&load_dir, &real_dir, &root_entry));
        // scan siblings for `**/*<ext>` files
        let scan_dir = match root_entry.strip_prefix(&real_dir) {
            Ok(rel) if rel.components().count() > 1 => {
                let first = rel.components().next().map(|c| c.as_os_str()).unwrap_or_default();
                real_dir.join(first)
            }
            _ => real_dir.clone(),
        };
        if let Ok(read_dir) = std::fs::read_dir(&scan_dir) {
            for file in read_dir.flatten() {
                let path = file.path();
                if path.extension().map(|e| e != ext.trim_start_matches('.')).unwrap_or(true) {
                    continue;
                }
                let normalized = path.to_string_lossy().replace('\\', "/");
                if normalized.contains("/internal/")
                    || normalized.contains("/source.")
                    || normalized.contains("/runtime")
                    || normalized.contains("/gui/")
                {
                    continue;
                }
                let base = normalized.trim_end_matches(&ext).to_string();
                if base.ends_with("/index") {
                    continue;
                }
                let specifier = format!("{pkg_name}/{base}");
                if entries.contains_key(&specifier) {
                    continue;
                }
                if let Some(resolved) = resolve_package(&specifier, from) {
                    entries.insert(specifier, to_load_path(&load_dir, &real_dir, &resolved));
                }
            }
        }
    }
    entries
}

/// `pluginRuntimeLoaderCode(specifier, entries)`: prefer forwarding a member of
/// the parent module when the member resolves to the same module instance.
pub fn pluginRuntimeLoaderCode(specifier: &str, entries: &HashMap<String, String>) -> String {
    if let Some(parent) = specifier.strip_suffix(&format!("/{}", specifier.rsplit('/').next().unwrap_or(""))) {
        if parent.starts_with("effect/") {
            let member = &specifier[parent.len() + 1..];
            let parent_resolved = entries.get(parent);
            let resolved = entries.get(specifier);
            if member != "index" && parent_resolved.is_some() && resolved.is_some() {
                return format!("() => require({parent:?})[{member:?}]");
            }
        }
    }
    format!("() => require({specifier:?})")
}

/// `createLoader(resolved)`: a cached, single-evaluation loader.
pub fn createLoader(resolved: &str) -> RuntimeModuleLoader {
    RuntimeModuleLoader { resolved: resolved.to_string(), cached: std::sync::Arc::new(std::sync::OnceLock::new()) }
}

/// `findNodeModulesDir(pkgName, from, realDir)`: walk up from `from` looking
/// for the `node_modules/<pkg>` directory whose realpath is `realDir`.
pub fn findNodeModulesDir(pkg_name: &str, from: &Path, real_dir: &Path) -> PathBuf {
    if real_dir.to_string_lossy().split(['/', '\\']).any(|c| c == "node_modules") {
        return real_dir.to_path_buf();
    }
    let mut dir = from.canonicalize().unwrap_or_else(|_| from.to_path_buf());
    loop {
        let candidate = dir.join("node_modules").join(pkg_name);
        if candidate.exists() && candidate.canonicalize().map(|p| p == real_dir.canonicalize().unwrap_or_else(|_| real_dir.to_path_buf())).unwrap_or(false) {
            return candidate;
        }
        match dir.parent() {
            Some(parent) => dir = parent.to_path_buf(),
            None => return real_dir.to_path_buf(),
        }
    }
}

/// `Bun.resolveSync(specifier, from)` stand-in: resolve a package specifier to
/// a file path without any registry logic.
fn resolve_package(specifier: &str, from: &Path) -> Option<PathBuf> {
    let (pkg, sub) = match specifier.find('/') {
        Some(idx) if specifier.starts_with('@') => {
            // scoped package: skip the second slash
            match specifier[idx + 1..].find('/') {
                Some(idx2) => (&specifier[..idx + 1 + idx2], &specifier[idx + 1 + idx2 + 1..]),
                None => (specifier, ""),
            }
        }
        Some(idx) => (&specifier[..idx], &specifier[idx + 1..]),
        None => (specifier, ""),
    };
    let mut dir = from.canonicalize().unwrap_or_else(|_| from.to_path_buf());
    loop {
        let candidate = dir.join("node_modules").join(pkg);
        if candidate.exists() {
            let target = if sub.is_empty() {
                candidate.join("package.json")
            } else {
                candidate.join(sub)
            };
            if target.exists() {
                return Some(target);
            }
            let index = candidate.join(if sub.is_empty() { "index.js" } else { sub }).with_extension("js");
            if index.exists() {
                return Some(index);
            }
        }
        match dir.parent() {
            Some(parent) => dir = parent.to_path_buf(),
            None => return None,
        }
    }
}

fn to_load_path(load_dir: &Path, real_dir: &Path, resolved: &Path) -> String {
    if load_dir == real_dir {
        return resolved.to_string_lossy().to_string();
    }
    match resolved.strip_prefix(real_dir) {
        Ok(rel) => load_dir.join(rel).to_string_lossy().to_string(),
        Err(_) => resolved.to_string_lossy().to_string(),
    }
}
