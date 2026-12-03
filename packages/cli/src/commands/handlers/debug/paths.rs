//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/commands/handlers/debug/paths.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { EOL } from "os"
//!   import { Effect, Option } from "effect"
//!   import { Global } from "@romacode/util/global"
//!   import { Commands } from "../../commands"
//!   import { Runtime } from "../../../framework/runtime"
//!   import { databasePath } from "../../../database-path"
//!
//! The global path registry comes from the runtime's Global service; this
//! port accepts it as the `GlobalPaths` struct (async Effect in the
//! original). The rendering logic is exact.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

/// The Global service paths, plus `db` added by this handler.
#[derive(Debug, Clone, Default)]
pub struct GlobalPaths {
    pub home: String,
    pub data: String,
    pub config: String,
    pub cache: String,
    pub state: String,
    pub tmp: String,
    pub bin: String,
    pub log: String,
    pub repos: String,
}

impl GlobalPaths {
    /// `paths = { ...global, db: databasePath(global.data) }`, in the entry
    /// order the original produced (spread order: home first, then the rest,
    /// then db).
    pub fn with_db(&self) -> Vec<(&'static str, String)> {
        vec![
            ("home", self.home.clone()),
            ("data", self.data.clone()),
            ("config", self.config.clone()),
            ("cache", self.cache.clone()),
            ("state", self.state.clone()),
            ("tmp", self.tmp.clone()),
            ("bin", self.bin.clone()),
            ("log", self.log.clone()),
            ("repos", self.repos.clone()),
            ("db", crate::database_path::database_path(&self.data)),
        ]
    }
}

pub fn eol() -> &'static str {
    if cfg!(windows) {
        "\r\n"
    } else {
        "\n"
    }
}

/// The handler output: one path when `--name` selects it, otherwise every
/// path padded to a 10-character key column.
pub fn render(paths: &GlobalPaths, name: Option<&str>) -> Result<String, String> {
    let entries = paths.with_db();
    match name {
        Some(name) => entries
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| format!("{value}{}", eol()))
            .ok_or_else(|| format!("unknown path name: {name}")),
        None => Ok(entries
            .iter()
            .map(|(key, value)| format!("{:<10} {}{}", key, value, eol()))
            .collect()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths() -> GlobalPaths {
        GlobalPaths {
            home: "/home/u".into(),
            data: "/home/u/.local/share".into(),
            config: "/home/u/.config".into(),
            cache: "/home/u/.cache".into(),
            state: "/home/u/.local/state".into(),
            tmp: "/tmp".into(),
            bin: "/home/u/.romacode/bin".into(),
            log: "/home/u/.local/share/log".into(),
            repos: "/home/u/.local/share/repos".into(),
        }
    }

    #[test]
    fn single_path_lookup() {
        let out = render(&paths(), Some("home")).unwrap();
        assert_eq!(out, "/home/u\n");
    }

    #[test]
    fn listing_pads_keys() {
        let out = render(&paths(), None).unwrap();
        assert!(out.starts_with("home       /home/u\n"));
        assert!(out.contains("db         "));
        assert_eq!(out.lines().count(), 10);
    }
}
