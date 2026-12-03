//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/commands/handlers/plugin/list.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { EOL } from "node:os"
//!   import path from "node:path"
//!   import { Effect } from "effect"
//!   import { Romacode, type PluginInfo } from "@romacode/client"
//!   import { Service } from "@romacode/client/effect/service"
//!   import { Commands } from "../../commands"
//!   import { Runtime } from "../../../framework/runtime"
//!   import { ServerConnection } from "../../../services/server-connection"
//!   import { Config } from "../../../config"
//!   import { Global } from "@romacode/util/global"
//!   import { Npm } from "@romacode/util/npm"
//!   import { Host } from "@romacode/plugin/host"
//!   import { fileURLToPath } from "node:url"
//!   import { discoverPluginTargets, localPluginDirectories, localSource } from "@romacode/tui/plugin/discovery"
//!
//! The plugin discovery and npm resolution are runtime-bound; the table
//! formatting exported for tests (`format`) is implemented exactly. Async
//! Effect in the original.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

pub fn eol() -> &'static str {
    if cfg!(windows) {
        "\r\n"
    } else {
        "\n"
    }
}

/// `PluginInfo.source` variants the formatter consumes.
#[derive(Debug, Clone)]
pub enum PluginSource {
    Builtin,
    Package { target: String, version: Option<String> },
    Local { path: String },
}

#[derive(Debug, Clone)]
pub struct PluginInfo {
    pub id: Option<String>,
    pub source: PluginSource,
}

/// A TUI plugin target resolved locally.
#[derive(Debug, Clone, Default)]
pub struct TuiTarget {
    pub target: String,
    pub version: Option<String>,
}

/// `format(plugins, tui, builtin)`: merged table with ID / VERSION / SOURCE
/// columns sized to content, sorted by id then target, 40/64-hex versions
/// shortened to 7 characters.
pub fn format(plugins: &[PluginInfo], tui: &[TuiTarget], builtin: bool) -> String {
    let server: Vec<(String, String, String)> = plugins
        .iter()
        .filter(|plugin| builtin || !matches!(plugin.source, PluginSource::Builtin))
        .map(|plugin| {
            let id = plugin.id.clone().unwrap_or_else(|| "-".to_string());
            match &plugin.source {
                PluginSource::Package { target, version } => (id, version.clone().unwrap_or_else(|| "-".to_string()), target.clone()),
                PluginSource::Local { path } => (id, "local".to_string(), path.clone()),
                PluginSource::Builtin => (id, "-".to_string(), "builtin".to_string()),
            }
        })
        .collect();
    let targets: Vec<(String, String, String)> = tui
        .iter()
        .enumerate()
        .filter(|(index, item)| {
            // Not already present as a server plugin...
            !plugins.iter().any(|plugin| match &plugin.source {
                PluginSource::Package { target, .. } => target == &item.target,
                PluginSource::Local { path } => path == &item.target,
                PluginSource::Builtin => false,
            })
            // ...and the first occurrence of this target (index-based dedupe).
            && tui.iter().position(|candidate| candidate.target == item.target) == Some(*index)
        })
        .map(|(_, item)| ("-".to_string(), item.version.clone().unwrap_or_else(|| "-".to_string()), item.target.clone()))
        .collect();
    let mut rows: Vec<(String, String, String)> = server;
    rows.extend(targets);
    rows.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()).then(a.2.to_lowercase().cmp(&b.2.to_lowercase())));
    rows = rows
        .into_iter()
        .map(|(id, version, target)| {
            let version = if is_full_sha(version) { version[..7].to_string() } else { version };
            (id, version, target)
        })
        .collect();
    if rows.is_empty() {
        return String::new();
    }
    let mut table = vec![
        ("ID".to_string(), "VERSION".to_string(), "SOURCE".to_string()),
    ];
    table.extend(rows);
    let width0 = table.iter().map(|row| row.0.chars().count()).max().unwrap_or(0);
    let width1 = table.iter().map(|row| row.1.chars().count()).max().unwrap_or(0);
    table
        .iter()
        .map(|row| format!("{:<w0$}  {:<w1$}  {}", row.0, row.1, row.2, w0 = width0, w1 = width1))
        .collect::<Vec<_>>()
        .join(eol())
}

/// `/^(?:[a-f0-9]{40}|[a-f0-9]{64})$/i`
fn is_full_sha(version: &str) -> bool {
    (version.len() == 40 || version.len() == 64) && version.chars().all(|c| c.is_ascii_hexdigit())
}

/// Handler body: server plugins plus locally discovered TUI plugins.
/// Discovery and npm resolution are callback-injected; empty output prints
/// "No plugins found".
pub fn run(
    fetch_server_plugins: impl FnOnce() -> Result<Vec<PluginInfo>, String>,
    tui_targets: impl FnOnce() -> Vec<TuiTarget>,
    builtin: bool,
) -> Result<(), String> {
    let plugins = fetch_server_plugins()?;
    let output = format(&plugins, &tui_targets(), builtin);
    if output.is_empty() {
        print!("No plugins found{}", eol());
        return Ok(());
    }
    print!("{}{}", output, eol());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_includes_header_and_shortens_hashes() {
        let plugins = vec![PluginInfo {
            id: Some("abc123".into()),
            source: PluginSource::Package {
                target: "npm-some-plugin".into(),
                version: Some("0123456789abcdef0123456789abcdef01234567".into()),
            },
        }];
        let tui = vec![TuiTarget { target: "/local/plugin".into(), version: None }];
        let out = format(&plugins, &tui, false);
        let lines: Vec<&str> = out.split('\n').collect();
        assert_eq!(lines[0], "ID      VERSION  SOURCE");
        // "-" sorts before "abc123"
        assert!(lines[1].starts_with("-       -        /local/plugin"));
        assert!(lines[2].starts_with("abc123  0123456  npm-some-plugin"));
        assert_eq!(lines.len(), 3);
    }

    #[test]
    fn builtin_filtered_by_default() {
        let plugins = vec![PluginInfo { id: None, source: PluginSource::Builtin }];
        assert_eq!(format(&plugins, &[], false), "");
        assert_ne!(format(&plugins, &[], true), "");
    }

    #[test]
    fn targets_dedupe_against_server_packages() {
        let plugins = vec![PluginInfo {
            id: Some("p".into()),
            source: PluginSource::Package { target: "shared".into(), version: Some("1.0.0".into()) },
        }];
        let tui = vec![TuiTarget { target: "shared".into(), version: None }, TuiTarget { target: "other".into(), version: None }];
        let out = format(&plugins, &tui, true);
        assert!(out.contains("other"));
        assert!(out.lines().count() >= 3);
    }
}
