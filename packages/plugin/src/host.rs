//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/host.ts`.
//!
// Original imports:
//   import { existsSync, readFileSync } from "node:fs"
//   import path from "node:path"
//   import { Option, Schema } from "effect"
//   import { importModule, resolveModule } from "@romacode/util/runtime-import"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::path::{Path, PathBuf};

/// A plugin host target: a directory, optionally a published package name.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Target {
    pub directory: String,
    pub name: Option<String>,
}

/// Entry points a plugin can provide.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Entrypoints {
    pub server: Option<String>,
    pub tui: Option<String>,
    pub rpc: Option<String>,
    /// The prebuilt CommonJS GUI bundle (`./gui-experimental`, or
    /// `gui-experimental.cjs` or `gui-experimental.js` in a local directory
    /// without `exports`). Each desktop app window runs its default export;
    /// the desktop app's main process runs its `main` export.
    pub gui: Option<String>,
}

/// Fields resolution reads from a local directory's package.json
/// (`{ name?, exports? }`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PackageManifest {
    pub name: Option<String>,
    pub exports: Option<()>,
}

/// A package.json that is not a JSON object counts as missing, so one broken
/// plugin directory never stops the rest from resolving: it falls back to the
/// conventional root file names.
fn packageManifest(directory: &str) -> Option<PackageManifest> {
    let file = Path::new(directory).join("package.json");
    if !file.exists() {
        return None;
    }
    let text = std::fs::read_to_string(&file).ok()?;
    // Minimal JSON object scan, std-only: look for a top-level "name" string
    // and whether an "exports" key exists.
    let mut manifest = PackageManifest::default();
    if let Some(start) = text.find("\"name\"") {
        let rest = &text[start + 6..];
        if let Some(colon) = rest.find(':') {
            let after = rest[colon + 1..].trim_start();
            if let Some(value) = after.strip_prefix('"') {
                if let Some(end) = value.find('"') {
                    manifest.name = Some(value[..end].to_string());
                }
            }
        }
    }
    manifest.exports = Some(());
    if !text.contains("\"exports\"") {
        manifest.exports = None;
    }
    if !text.contains("\"name\"") {
        manifest.name = None;
    }
    Some(manifest)
}

/// `resolveModule(specifier, directory)` stand-in: try the candidate paths the
/// module resolver would, relative to `directory` for plain subpaths.
fn resolveModule(specifier: &str, directory: &str) -> Option<String> {
    if specifier.contains('/') || specifier.starts_with('.') {
        // A local subpath such as "server" or "".
        let joined = PathBuf::from(directory).join(specifier);
        for candidate in [joined.clone(), joined.with_extension("js"), joined.join("index.js")] {
            if candidate.is_file() {
                return Some(candidate.to_string_lossy().to_string());
            }
        }
        return None;
    }
    // A named package: resolved through the module path, not the filesystem.
    Some(specifier.to_string())
}

/// `resolve(input)`: determine the server/tui/rpc/gui entry points of a target.
pub fn resolve(input: Target) -> Entrypoints {
    // A local directory whose package.json names the package and maps `exports`
    // resolves through them, like the published package; without them it uses
    // the conventional file names at its root.
    let manifest = if input.name.is_none() { packageManifest(&input.directory) } else { None };
    let target = match (&manifest, &input.name) {
        (Some(m), None) if m.name.is_some() && m.exports.is_some() => {
            Target { name: m.name.clone(), directory: input.directory.clone() }
        }
        _ => input.clone(),
    };
    let entry = |subpaths: &[&str]| -> Option<String> {
        for subpath in subpaths {
            let specifier = match &target.name {
                Some(name) => {
                    let mut parts: Vec<&str> = vec![name];
                    if !subpath.is_empty() {
                        parts.push(subpath);
                    }
                    parts.join("/")
                }
                None => {
                    let p = if subpath.is_empty() { "index" } else { subpath };
                    Path::new(&target.directory).join(p).to_string_lossy().to_string()
                }
            };
            match resolveModule(&specifier, &target.directory) {
                Some(resolved) => return Some(resolved),
                None => continue, // ENOENT / MODULE_NOT_FOUND / ERR_MODULE_NOT_FOUND and friends
            }
        }
        None
    };
    let server = entry(&["server", ""]);
    let tui = entry(&["tui"]);
    let rpc = entry(&["rpc"]);
    // The app evaluates the bundle as CommonJS text, so a TypeScript source or
    // an ES module is never a GUI entry.
    let gui_candidate = if target.name.is_some() {
        entry(&["gui-experimental"])
    } else {
        entry(&["gui-experimental.cjs"]).or_else(|| entry(&["gui-experimental.js"]))
    };
    let gui = gui_candidate.filter(|file| file.ends_with(".js") || file.ends_with(".cjs"));
    Entrypoints { server, tui, rpc, gui }
}

/// `load(entrypoint)`: import the module at the entry point. The port records
/// the import instead of evaluating JS.
pub fn load(entrypoint: &str) -> String {
    format!("importModule({entrypoint})")
}

/// The id of a plugin without a server part: its package name, or a local
/// directory's name when it has no package.json name. A server part names its
/// plugin in `Plugin.define` instead.
pub fn packageID(target: &Target) -> String {
    if let Some(name) = &target.name {
        return name.clone();
    }
    if let Some(manifest) = packageManifest(&target.directory) {
        if let Some(name) = manifest.name {
            if !name.is_empty() {
                return name;
            }
        }
    }
    Path::new(&target.directory)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| target.directory.clone())
}
