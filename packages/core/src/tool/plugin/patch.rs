//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool/plugin/patch.ts`.
//!
//! The `patch` tool: applies multi-file edits described as a single patch in
//! the `*** Begin Patch` format. Hunks are add, delete, and update (with
//! optional move). All hunks are prepared and verified before any write, so
/// a failure leaves the tree untouched; completed files are named in the
/// failure message.
//!
//! Original imports:
//!   import type { Context } from "@romacode/plugin/effect/plugin"
//!   import { ToolFailure } from "@romacode/ai/effect"
//!   import { FileDiff } from "@romacode/schema/file-diff"
//!   import { Effect, Result, Schema } from "effect"
//!   import { Bom } from "@romacode/util/bom"
//!   import { Flag } from "../../flag.js"
//!   import { toolFailure } from "../runtime.js"
//!   import { Environment } from "../../environment/index.js"
//!   import { Formatter } from "../../formatter.js"
//!   import { FileMutation } from "../../file-mutation.js"
//!   import { FileAccess } from "../../file-access.js"
//!   import { Patch } from "@romacode/util/patch"
//!   import { Permission } from "../../permission.js"
//!   import DESCRIPTION from "../patch.txt"
//!   import GRAMMAR from "../patch-grammar.txt"
//!   import { fileDiff } from "./file-diff.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Tool name (TypeScript: `name`).
pub const NAME: &str = "patch";

/// Parameter schema description (TypeScript: the `.annotate` description).
pub const PARAM_DESCRIPTION: &str = "The full patch text describing add, update, and delete operations";

/// Tool input (TypeScript: `Input`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Input {
    pub patchText: String,
}

/// Tool output (TypeScript: `Output = Schema.Record(String, Never)`: the
/// multi-file patch contract intentionally leaves structured output empty).
pub type Output = std::collections::BTreeMap<String, ()>;

/// The freeform grammar tag (TypeScript: `freeform: { type: "lark", grammar }`).
pub const FREEFORM_TYPE: &str = "lark";

/// One parsed hunk (TypeScript: `Patch.Hunk`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hunk {
    Add { path: String, contents: String },
    Delete { path: String },
    Update { path: String, move_path: Option<String>, chunks: Vec<Chunk> },
}

/// One `@@` chunk of an update hunk (TypeScript: `Patch.Chunk`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Chunk {
    /// Context lines (space prefix), removals (`-`), additions (`+`).
    pub lines: Vec<(LineKind, String)>,
    /// The optional context anchor after `@@`.
    pub context: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    Context,
    Remove,
    Add,
}

/// A prepared hunk with its before/after text
/// (TypeScript: `Prepared`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Prepared {
    Add {
        path: String,
        target: String,
        content: String,
        before: String,
        after: String,
    },
    Delete {
        path: String,
        target: String,
        before: String,
        after: String,
    },
    Update {
        path: String,
        target: String,
        content: String,
        before: String,
        after: String,
        move_target: Option<String>,
    },
}

impl Prepared {
    pub fn target(&self) -> &str {
        match self {
            Prepared::Add { target, .. } | Prepared::Delete { target, .. } | Prepared::Update { target, .. } => target,
        }
    }
}

/// Execution failure (TypeScript: `ToolFailure`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolFailure {
    pub message: String,
}

/// One file diff record (TypeScript: `FileDiff.Info` via `patchFile`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PatchFile {
    pub file: String,
    pub status: String,
    pub patch: String,
}

/// Parses patch text into hunks (TypeScript: `Patch.parse`). Accepts the
/// `*** Begin Patch` ... `*** End Patch` envelope with or without it.
pub fn parse(patch_text: &str) -> Result<Vec<Hunk>, String> {
    let body = stripEnvelope(patch_text);
    let mut hunks: Vec<Hunk> = Vec::new();
    let mut lines = body.lines().peekable();
    while let Some(line) = lines.next() {
        if let Some(path) = line.strip_prefix("*** Add File: ") {
            let path = path.trim().to_string();
            let mut contents = String::new();
            while let Some(next) = lines.peek() {
                if let Some(content) = next.strip_prefix('+') {
                    contents.push_str(content);
                    contents.push('\n');
                    lines.next();
                } else {
                    break;
                }
            }
            hunks.push(Hunk::Add { path, contents });
        } else if let Some(path) = line.strip_prefix("*** Delete File: ") {
            hunks.push(Hunk::Delete {
                path: path.trim().to_string(),
            });
        } else if let Some(rest) = line.strip_prefix("*** Update File: ") {
            let path = rest.trim().to_string();
            let mut move_path = None;
            let mut chunks: Vec<Chunk> = Vec::new();
            let mut current: Option<Chunk> = None;
            while let Some(next) = lines.peek() {
                let next = *next;
                if let Some(target) = next.strip_prefix("*** Move to: ") {
                    move_path = Some(target.trim().to_string());
                    lines.next();
                } else if next.starts_with("@@") {
                    if let Some(chunk) = current.take() {
                        chunks.push(chunk);
                    }
                    current = Some(Chunk {
                        lines: Vec::new(),
                        context: Some(next[2..].trim().to_string()),
                    });
                    lines.next();
                } else if next.starts_with("*** ") {
                    break;
                } else if let Some(content) = next.strip_prefix('+') {
                    current.get_or_insert_with(|| Chunk::default()).lines.push((LineKind::Add, content.to_string()));
                    lines.next();
                } else if let Some(content) = next.strip_prefix('-') {
                    current.get_or_insert_with(|| Chunk::default()).lines.push((LineKind::Remove, content.to_string()));
                    lines.next();
                } else if let Some(content) = next.strip_prefix(' ') {
                    current.get_or_insert_with(|| Chunk::default()).lines.push((LineKind::Context, content.to_string()));
                    lines.next();
                } else if next.is_empty() {
                    lines.next();
                } else {
                    break;
                }
            }
            if let Some(chunk) = current.take() {
                chunks.push(chunk);
            }
            hunks.push(Hunk::Update {
                path,
                move_path,
                chunks,
            });
        } else if line.trim().is_empty() {
            continue;
        } else {
            return Err(format!("patch verification failed: unrecognized line: {line}"));
        }
    }
    Ok(hunks)
}

/// Strips the `*** Begin Patch` / `*** End Patch` envelope.
fn stripEnvelope(text: &str) -> String {
    let mut body = text.trim();
    if let Some(rest) = body.strip_prefix("*** Begin Patch") {
        body = rest.trim_start_matches(['\n', '\r']);
    }
    if let Some(rest) = body.strip_suffix("*** End Patch") {
        body = rest.trim_end_matches(['\n', '\r']);
    }
    body.to_string()
}

/// Derives updated content from a hunk's chunks against the original text
/// (TypeScript: `Patch.derive`).
pub fn derive(hunk_path: &str, chunks: &[Chunk], original: &str) -> Result<String, String> {
    let mut lines: Vec<String> = original.split('\n').map(str::to_string).collect();
    for chunk in chunks {
        // Locate the context anchor in the current lines.
        let context_lines: Vec<&str> = chunk
            .lines
            .iter()
            .filter(|(kind, _)| *kind == LineKind::Context || *kind == LineKind::Remove)
            .map(|(_, text)| text.as_str())
            .collect();
        let position = if context_lines.is_empty() {
            0
        } else {
            findWindow(&lines, &context_lines)
                .ok_or_else(|| format!("patch verification failed: context not found in {hunk_path}"))?
        };
        // Rebuild the window: removals dropped, additions inserted.
        let mut rebuilt: Vec<String> = Vec::new();
        let mut consumed = 0usize;
        for (kind, text) in &chunk.lines {
            match kind {
                LineKind::Context => {
                    rebuilt.push(text.clone());
                    consumed += 1;
                }
                LineKind::Remove => {
                    consumed += 1;
                }
                LineKind::Add => {
                    rebuilt.push(text.clone());
                }
            }
        }
        // Anything past the matched window in this chunk is appended.
        let window_end = position + consumed;
        let tail: Vec<String> = lines[window_end.min(lines.len())..].to_vec();
        lines.splice(position..window_end.min(lines.len()), rebuilt);
        lines.extend(tail);
    }
    let mut result = lines.join("\n");
    // Keep the original's trailing newline shape.
    if original.ends_with('\n') && !result.ends_with('\n') {
        result.push('\n');
    }
    Ok(result)
}

/// Finds the first window in `lines` matching `window` exactly.
fn findWindow(lines: &[String], window: &[&str]) -> Option<usize> {
    if window.len() > lines.len() {
        return None;
    }
    for start in 0..=(lines.len() - window.len()) {
        if lines[start..start + window.len()]
            .iter()
            .zip(window.iter())
            .all(|(line, expected)| line == expected)
        {
            return Some(start);
        }
    }
    None
}

/// Trims common indentation from diff lines (TypeScript: `trimDiff`).
pub fn trimDiff(diff: &str) -> String {
    let lines: Vec<&str> = diff.split('\n').collect();
    let content: Vec<&&str> = lines
        .iter()
        .filter(|line| {
            let line = **line;
            (line.starts_with('+') || line.starts_with('-') || line.starts_with(' '))
                && !line.starts_with("---")
                && !line.starts_with("+++")
        })
        .collect();
    if content.is_empty() {
        return diff.to_string();
    }
    let mut indent = usize::MAX;
    for line in &content {
        let value = &line[1..];
        if value.trim().is_empty() {
            continue;
        }
        let leading = value.len() - value.trim_start().len();
        indent = indent.min(leading);
    }
    if indent == usize::MAX || indent == 0 {
        return diff.to_string();
    }
    lines
        .iter()
        .map(|line| {
            let line = *line;
            if (line.starts_with('+') || line.starts_with('-') || line.starts_with(' '))
                && !line.starts_with("---")
                && !line.starts_with("+++")
            {
                let cut = 1 + indent.min(line.len() - 1);
                format!("{}{}", &line[..1], &line[cut..])
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Builds one file record (TypeScript: `patchFile`).
pub fn patchFile(change: &Prepared, after: Option<&str>) -> PatchFile {
    let target = match change {
        Prepared::Update { move_target, target, .. } => move_target.clone().unwrap_or_else(|| target.clone()),
        _ => change.target().to_string(),
    };
    let (before, status) = match change {
        Prepared::Add { before, .. } => (before.clone(), "added"),
        Prepared::Delete { before, .. } => (before.clone(), "deleted"),
        Prepared::Update { before, .. } => (before.clone(), "modified"),
    };
    let after = after.map(str::to_string).unwrap_or_else(|| match change {
        Prepared::Add { after, .. } | Prepared::Delete { after, .. } | Prepared::Update { after, .. } => {
            after.clone()
        }
    });
    PatchFile {
        file: target,
        status: status.to_string(),
        patch: trimDiff(&unified(before, &after)),
    }
}

/// Minimal unified diff (TypeScript: `fileDiff`'s patch body).
fn unified(before: &str, after: &str) -> String {
    let before_lines: Vec<&str> = before.lines().collect();
    let after_lines: Vec<&str> = after.lines().collect();
    let mut patch = String::new();
    patch.push_str("--- a\n+++ b\n");
    let mut index = 0usize;
    while index < before_lines.len() || index < after_lines.len() {
        let removed = before_lines.get(index).copied();
        let added = after_lines.get(index).copied();
        if removed == added {
            index += 1;
            continue;
        }
        if let Some(line) = removed {
            patch.push_str(&format!("-{line}\n"));
        }
        if let Some(line) = added {
            patch.push_str(&format!("+{line}\n"));
        }
        index += 1;
    }
    patch
}

/// The tool result (TypeScript: the execute return).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolResult {
    pub output: Output,
    pub content: String,
    pub files: Vec<PatchFile>,
}

/// Applies the patch (TypeScript: the `execute` closure). All hunks are
/// prepared and verified before any write; the error message names files
/// completed before the failure.
pub fn execute(input: &Input) -> Result<ToolResult, ToolFailure> {
    let mut completed: Vec<String> = Vec::new();
    if input.patchText.is_empty() {
        return Err(ToolFailure {
            message: "patchText is required".to_string(),
        });
    }
    let hunks = parse(&input.patchText)
        .map_err(|error| ToolFailure { message: error })?;
    if hunks.is_empty() {
        return Err(ToolFailure {
            message: "patch rejected: empty patch".to_string(),
        });
    }
    let mut prepared: Vec<Prepared> = Vec::new();
    // Prepare all hunks before writing any.
    for hunk in &hunks {
        match hunk {
            Hunk::Add { path, contents } => {
                prepared.push(Prepared::Add {
                    path: path.clone(),
                    target: path.clone(),
                    content: contents.clone(),
                    before: String::new(),
                    after: crate::file_mutation::splitBom(contents).0,
                });
            }
            Hunk::Delete { path } => {
                let before = std::fs::read_to_string(path).map_err(|_| ToolFailure {
                    message: format!("patch verification failed: Failed to delete {path}: file does not exist"),
                })?;
                prepared.push(Prepared::Delete {
                    path: path.clone(),
                    target: path.clone(),
                    before: crate::file_mutation::splitBom(&before).0,
                    after: String::new(),
                });
            }
            Hunk::Update {
                path,
                move_path,
                chunks,
            } => {
                let original = std::fs::read_to_string(path).map_err(|_| ToolFailure {
                    message: format!(
                        "patch verification failed: Failed to read file to update {path}: file does not exist"
                    ),
                })?;
                let before = crate::file_mutation::splitBom(&original).0;
                let updated = derive(path, chunks, &original).map_err(|error| ToolFailure { message: error })?;
                prepared.push(Prepared::Update {
                    path: path.clone(),
                    target: path.clone(),
                    content: updated.clone(),
                    before,
                    after: crate::file_mutation::splitBom(&updated).0,
                    move_target: move_path.clone(),
                });
            }
        }
    }
    // Apply the prepared hunks in order.
    for change in &prepared {
        match change {
            Prepared::Add { path, content, .. } => {
                if let Some(parent) = std::path::Path::new(path).parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                std::fs::write(path, content).map_err(|error| fail(&mut completed, &format!("Failed to write {path}"), &error))?;
                completed.push(path.clone());
            }
            Prepared::Delete { path, .. } => {
                std::fs::remove_file(path)
                    .map_err(|error| fail(&mut completed, &format!("Failed to delete {path}"), &error))?;
                completed.push(path.clone());
            }
            Prepared::Update {
                path,
                content,
                move_target,
                ..
            } => {
                let destination = move_target.clone().unwrap_or_else(|| path.clone());
                if let Some(parent) = std::path::Path::new(&destination).parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                std::fs::write(&destination, content).map_err(|error| {
                    fail(&mut completed, &format!("Failed to write {destination}"), &error)
                })?;
                if let Some(move_target) = move_target {
                    if move_target != path {
                        std::fs::remove_file(path).map_err(|error| {
                            fail(
                                &mut completed,
                                &format!("Wrote {move_target} but failed to remove {path}"),
                                &error,
                            )
                        })?;
                    }
                }
                completed.push(destination);
            }
        }
    }
    let files: Vec<PatchFile> = prepared.iter().map(|change| patchFile(change, None)).collect();
    let content = [
        "Success. Updated the following files:".to_string(),
        files
            .iter()
            .map(|file| {
                let marker = match file.status.as_str() {
                    "added" => "A",
                    "deleted" => "D",
                    _ => "M",
                };
                format!("{marker} {}", file.file)
            })
            .collect::<Vec<_>>()
            .join("\n"),
    ]
    .join("\n");
    Ok(ToolResult {
        output: Output::default(),
        content,
        files,
    })
}

/// Builds the mid-application failure (TypeScript: `fail`).
fn fail(completed: &[String], operation: &str, error: &dyn std::fmt::Display) -> ToolFailure {
    let mut message = format!("{operation}: {error}");
    if !completed.is_empty() {
        message.push_str(&format!(
            ". Completed before failure: {}",
            completed.join(", ")
        ));
    }
    ToolFailure { message }
}
