//! Rust counterpart of the TypeScript module `romacode/packages/core/src/formatter.ts`.
//!
//! External code formatters (prettier, gofmt, ...): the registry holds one
//! `Info` per formatter name; running `file` resolves the matching formatter
//! for the file's extension, checks its `enabled` command, substitutes `$FILE`
//! in its arguments and executes it in the location directory, treating exit
//! code 0 as success.
//!
//! Original imports:
//!   import { Context, Effect, Layer } from "effect"
//!   import { ChildProcess } from "effect/process"
//!   import path from "path"
//!   import { makeLocationNode } from "@romacode/util/effect/app-node"
//!   import { AppProcess } from "@romacode/util/process"
//!   import type { FileAccess } from "./file-access.js"
//!   import { Location } from "./location.js"
//!   import type { Info } from "./formatter/builtins.js"
//!   import { State } from "./state.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::HashMap;
use std::path::Path;
use std::process::Command;
use std::sync::Mutex;

/// One formatter definition (TypeScript: `Info` from `formatter/builtins`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Info {
    /// Unique formatter name.
    pub name: String,
    /// File extensions (including the dot) this formatter handles.
    pub extensions: Vec<String>,
    /// The command arguments; `$FILE` is replaced by the target path.
    pub command: Vec<String>,
    /// Extra environment variables passed to the formatter process.
    pub environment: HashMap<String, String>,
    /// Resolves to the command to run, `false` when the formatter is
    /// unavailable (TypeScript: `enabled`).
    pub enabled: Option<Vec<String>>,
}

/// The formatter registry (TypeScript: `Data`).
#[derive(Debug, Clone, Default)]
pub struct Data {
    pub formatters: Vec<Info>,
}

/// Editor over the registry (TypeScript: `Editor`).
pub struct Editor<'a> {
    pub data: &'a mut Data,
}

impl<'a> Editor<'a> {
    /// Replaces or appends by name (TypeScript: `set`).
    pub fn set(&mut self, formatter: Info) {
        match self
            .data
            .formatters
            .iter_mut()
            .find(|item| item.name == formatter.name)
        {
            Some(existing) => *existing = formatter,
            None => self.data.formatters.push(formatter),
        }
    }

    /// Removes by name (TypeScript: `remove`).
    pub fn remove(&mut self, name: &str) {
        self.data.formatters.retain(|formatter| formatter.name != name);
    }
}

/// Result of running formatters over one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormatOutcome {
    /// A formatter ran and exited 0.
    Formatted { command: Vec<String> },
    /// A formatter ran and exited non-zero.
    Failed { command: Vec<String>, exit_code: i32 },
    /// No formatter matched the file's extension.
    NoFormatter,
}

/// The formatter service (TypeScript: `Service`).
pub struct Service {
    state: Mutex<Data>,
    /// Working directory formatter commands run in
    /// (TypeScript: `location.directory`).
    directory: Mutex<String>,
}

impl Service {
    pub fn new(directory: impl Into<String>) -> Service {
        Service {
            state: Mutex::new(Data::default()),
            directory: Mutex::new(directory.into()),
        }
    }

    pub fn transform(&self, update: impl FnOnce(&mut Editor<'_>)) {
        let mut state = self.state.lock().unwrap();
        let mut editor = Editor { data: &mut state };
        update(&mut editor);
    }

    pub fn set_directory(&self, directory: impl Into<String>) {
        *self.directory.lock().unwrap() = directory.into();
    }

    /// File extension including the dot (TypeScript: `path.extname`).
    fn extension(filepath: &str) -> String {
        Path::new(filepath)
            .extension()
            .map(|extension| format!(".{}", extension.to_string_lossy()))
            .unwrap_or_default()
    }

    /// Runs the matching formatters over one file
    /// (TypeScript: `file`). `target_environment_local` mirrors the
    /// TypeScript `target.environment.local` guard: a formatter only acts on
    /// files on this host's disk.
    pub fn file(&self, filepath: &str, target_environment_local: bool) -> FormatOutcome {
        if !target_environment_local {
            return FormatOutcome::NoFormatter;
        }
        let extension = Self::extension(filepath);
        let matching: Vec<Info> = self
            .state
            .lock()
            .unwrap()
            .formatters
            .iter()
            .filter(|formatter| formatter.extensions.iter().any(|item| item == &extension))
            .cloned()
            .collect();
        for formatter in matching {
            // `enabled` decides the concrete command; `None` keeps looking.
            let Some(enabled) = formatter.enabled.clone() else {
                continue;
            };
            let cmd: Vec<String> = enabled
                .iter()
                .map(|argument| argument.replace("$FILE", filepath))
                .collect();
            match run_formatter(&cmd, &self.directory.lock().unwrap(), &formatter.environment) {
                Ok(exit_code) if exit_code == 0 => {
                    return FormatOutcome::Formatted { command: cmd };
                }
                Ok(exit_code) => return FormatOutcome::Failed { command: cmd, exit_code },
                Err(_) => continue,
            }
        }
        FormatOutcome::NoFormatter
    }

    /// The registered formatter names, in registration order.
    pub fn names(&self) -> Vec<String> {
        self.state
            .lock()
            .unwrap()
            .formatters
            .iter()
            .map(|formatter| formatter.name.clone())
            .collect()
    }
}

/// Executes the formatter command with stdout/stderr discarded
/// (TypeScript: `processes.run(ChildProcess.make(...))`).
fn run_formatter(
    cmd: &[String],
    cwd: &str,
    environment: &HashMap<String, String>,
) -> Result<i32, String> {
    let Some(program) = cmd.first() else {
        return Err("empty formatter command".to_string());
    };
    let mut command = Command::new(program);
    command.args(&cmd[1..]).current_dir(cwd).envs(environment);
    let output = command
        .output()
        .map_err(|error| error.to_string())?;
    Ok(output.status.code().unwrap_or(-1))
}
