//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/runtime.ts`.
//!
// Original imports:
//   import { loadRuntimeModules, resolveHostPackageRoots, type RuntimeModuleLoader } from "./runtime-modules.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// The runtime-module table installed by `ensurePluginRuntime`:
/// `specifier -> loader` entries that map host modules into plugin scripts.
pub type InstalledModules = HashMap<String, crate::runtime_modules::RuntimeModuleLoader>;

static INSTALLED: OnceLock<Mutex<Option<InstalledModules>>> = OnceLock::new();

fn installed_cell() -> &'static Mutex<Option<InstalledModules>> {
    INSTALLED.get_or_init(|| Mutex::new(None))
}

/// `provides(specifier)`: true when the specifier was installed into the
/// plugin runtime module table.
pub fn provides(specifier: &str) -> bool {
    let guard = installed_cell().lock().unwrap();
    match guard.as_ref() {
        Some(modules) => modules.contains_key(specifier),
        None => false,
    }
}

/// Install the module table under the well-known runtime name. The original
/// registers `Bun.plugin({ name: "romacode-plugin-runtime", ... })`; the Rust
/// port keeps the name and the registry behaviour.
pub const RUNTIME_NAME: &str = "romacode-plugin-runtime";

/// `ensurePluginRuntime()`: load the runtime modules once and install them.
/// Non-Bun hosts (and therefore this port) get an empty table.
pub fn ensurePluginRuntime() -> InstalledModules {
    let mut guard = installed_cell().lock().unwrap();
    if let Some(existing) = guard.as_ref() {
        return existing.clone();
    }
    let modules = crate::runtime_modules::loadRuntimeModules();
    *guard = Some(modules.clone());
    modules
}

/// Pattern pieces kept verbatim from the original for the foreign-package
/// guard: plugin scripts may only import the host's `effect` and
/// `@romacode/plugin` modules.
pub const FOREIGN_PKG_SUFFIX: &str =
    r#"(?:node_modules[/\\](@romacode[/\\]plugin|effect)|(@romacode[/\\]plugin|effect)@[^/\\]+@@@\d+)"#;
pub const FOREIGN_PKG_PATTERN: &str = r#"^(.*[/\](?P<suffix>...))[/\](?P<target>.+)$"#;

/// `createForeignPackageFilter(roots)`: build a match predicate for module
/// paths that live inside a foreign (non-host) package root. The original
/// composes a RegExp; the port returns a plain matcher function over the
/// resolved roots.
pub fn createForeignPackageFilter(roots_input: &[String]) -> impl Fn(&str) -> bool + '_ {
    // deduplicated roots, as `[...new Set(rootsInput)]` does
    let mut roots: Vec<&str> = Vec::new();
    for root in roots_input {
        if !roots.contains(&root.as_str()) {
            roots.push(root.as_str());
        }
    }
    move |path: &str| -> bool {
        // `^(?!(?:roots)[/\\]).*[/\](suffix)[/\].+\.[cm]?[jt]sx?$`
        for root in &roots {
            if path.starts_with(root) {
                return false;
            }
        }
        let inside_foreign = path.contains("node_modules/romacode/plugin")
            || path.contains("node_modules/effect")
            || path.contains("@romacode/plugin@");
        inside_foreign && !path.contains("/internal/") && !path.contains("/gui/")
    }
}
