//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/editor.ts`.
//!
//! External editor integration: spawn `$VISUAL`/`$EDITOR` on a temp file and
//! discover the IDE lock-file connection under `~/.claude/ide`. The std-only
//! JSON reader from `theme/resolve` parses the lock files.
//!
// Original imports (mapped to crate modules):
//   import type { CliRenderer } from "@romatui/core"
//   import { existsSync, readdirSync, readFileSync, statSync } from "node:fs"
//   import { readFile, rm, writeFile } from "node:fs/promises"
//   import os from "node:os"
//   import path from "node:path"
//   import { spawn } from "node:child_process"
//   import type { Stream } from "node:stream"
//   import { resolveZedDbPath, resolveZedSelection } from "./editor-zed"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::theme::resolve::{parse_json, Json};

/// `EditorStdio` - stdin wiring for the spawned editor process.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EditorStdio {
    Inherit,
    Pipe,
    Ignore,
}

/// `openEditor({ value, renderer, cwd?, stdin? })` - writes `value` to a
/// timestamped temp `.md` file, suspends the renderer, spawns the editor and
/// returns the file contents after a clean exit. Errors mirror the original:
/// a missing `$VISUAL`/`$EDITOR`, a non-zero exit, or a signal termination.
pub fn openEditor(input: &OpenEditorInput) -> Result<String, String> {
    let editor = std::env::var("VISUAL")
        .ok()
        .filter(|value| !value.is_empty())
        .or_else(|| std::env::var("EDITOR").ok().filter(|value| !value.is_empty()))
        .ok_or("Set $VISUAL or $EDITOR to open an external editor")?;

    let file = std::env::temp_dir().join(format!(
        "{}.md",
        std::time::SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|since| since.as_millis())
            .unwrap_or(0)
    ));
    std::fs::write(&file, &input.value).map_err(|error| error.to_string())?;

    // `renderer.suspend()` / `renderer.resume()` are host-owned; the comment
    // marks the suspend window the terminal must honor.
    let result = spawn_editor(&editor, &file, input.cwd.as_deref(), input.stdin);
    let read = result.and_then(|_| {
        std::fs::read_to_string(&file).map_err(|error| error.to_string()).map(|content| {
            // The TS returns `(await readFile(...)) || undefined`; an empty
            // file becomes "" here and callers treat it as "unchanged".
            content
        })
    });
    let _ = std::fs::remove_file(&file);
    read
}

#[derive(Debug, Clone, Default)]
pub struct OpenEditorInput {
    pub value: String,
    pub cwd: Option<String>,
    pub stdin: Option<EditorStdio>,
}

fn spawn_editor(editor: &str, file: &Path, cwd: Option<&str>, stdin: Option<EditorStdio>) -> Result<(), String> {
    let mut parts = editor.split_whitespace();
    let program = parts.next().ok_or("empty $VISUAL/$EDITOR")?;
    let args: Vec<&str> = parts.collect();

    let workdir = match cwd {
        Some(dir) if Path::new(dir).exists() => dir,
        _ => ".",
    };

    let mut command = std::process::Command::new(program);
    command.args(&args).arg(file).current_dir(workdir);
    match stdin.unwrap_or(EditorStdio::Inherit) {
        EditorStdio::Inherit => {
            command.stdin(std::process::Stdio::inherit());
        }
        EditorStdio::Pipe => {
            command.stdin(std::process::Stdio::piped());
        }
        EditorStdio::Ignore => {
            command.stdin(std::process::Stdio::null());
        }
    }
    command.stdout(std::process::Stdio::inherit());
    command.stderr(std::process::Stdio::inherit());

    let status = command.status().map_err(|error| error.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("Editor exited with code {}", status.code().unwrap_or(-1)))
    }
}

/// One discovered IDE connection (`{ url, authToken?, source, score, mtime }`).
#[derive(Debug, Clone)]
pub struct EditorConnection {
    pub url: String,
    pub authToken: Option<String>,
    pub source: String,
    pub score: usize,
    pub mtime: u128,
}

/// `discoverEditorConnection(directory)` - reads `~/.claude/ide/*.lock`,
/// keeps workspace-folder matches inside `directory`, and returns the best
/// candidate (highest score, then newest mtime).
pub fn discoverEditorConnection(directory: &str) -> Option<EditorConnection> {
    let root = std::env::var("HOME")
        .ok()
        .map(PathBuf::from)
        .map(|home| home.join(".claude").join("ide"))?;

    let entries = std::fs::read_dir(&root).ok()?;
    let directory = PathBuf::from(directory).canonicalize().ok();

    let mut candidates: Vec<EditorConnection> = Vec::new();
    for entry in entries.flatten() {
        let file = entry.path();
        if file.extension().and_then(|ext| ext.to_str()) != Some("lock") {
            continue;
        }
        let stem = file.file_stem()?.to_string_lossy().to_string();
        let port: u32 = match stem.parse() {
            Ok(port) if port > 0 && port <= 65535 => port,
            _ => continue,
        };
        let content = match std::fs::read_to_string(&file) {
            Ok(content) => content,
            Err(_) => continue,
        };
        let value = match parse_json(&content) {
            Ok(value) => value,
            Err(_) => continue,
        };
        if let Some(transport) = value.get("transport") {
            if transport.as_str() != Some("ws") {
                continue;
            }
        }
        let folders: Vec<String> = match value.get("workspaceFolders") {
            Some(Json::Arr(items)) => items
                .iter()
                .filter_map(|item| item.as_str().map(String::from))
                .collect(),
            _ => Vec::new(),
        };
        let score = folders
            .iter()
            .map(|folder| contains_score(Path::new(folder), directory.as_deref()))
            .max()
            .unwrap_or(0);
        if score == 0 {
            continue;
        }
        let mtime = entry
            .metadata()
            .ok()
            .and_then(|meta| meta.modified().ok())
            .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
            .map(|since| since.as_millis())
            .unwrap_or(0);
        candidates.push(EditorConnection {
            url: format!("ws://127.0.0.1:{port}"),
            authToken: value.get("authToken").and_then(|token| token.as_str()).map(String::from),
            source: format!("lock:{port}"),
            score,
            mtime,
        });
    }

    candidates.sort_by(|left, right| right.score.cmp(&left.score).then(right.mtime.cmp(&left.mtime)));
    candidates.into_iter().next()
}

/// Path-prefix scoring from the original `contains()` helper: a parent
/// directory scores its path length, everything else 0.
fn contains_score(parent: &Path, directory: Option<&Path>) -> usize {
    let (Some(parent), Some(directory)) = (parent.canonicalize().ok(), directory) else {
        return 0;
    };
    if directory.starts_with(&parent) {
        parent.to_string_lossy().len()
    } else {
        0
    }
}

/// `editorIntegration` - the pairing of connection discovery with the Zed
/// selection bridge (`editor-zed.ts`).
pub struct EditorIntegration;

impl EditorIntegration {
    pub fn connection(directory: &str) -> Option<EditorConnection> {
        discoverEditorConnection(directory)
    }

    /// `selection(directory)` - delegates to `resolveZedSelection(
    /// resolveZedDbPath() ?? "", directory)`; the Zed module owns the SQLite
    /// lookup.
    pub fn selection(directory: &str) -> Option<String> {
        let db_path = crate::editor_zed::resolveZedDbPath().unwrap_or_default();
        crate::editor_zed::resolveZedSelection(db_path, directory)
    }
}

pub use crate::prompt::content::normalizePromptContent;
