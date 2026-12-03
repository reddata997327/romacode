//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool/plugin/glob.ts`.
//!
//! The `glob` tool: fast file-path pattern matching backed by the search
//! runtime, bounded by a result limit, returning location-relative paths.
//! Non-directory search paths fail; invalid globs fail with a dedicated
//! message.
//!
//! Original imports:
//!   import { ToolFailure } from "@romacode/ai/effect"
//!   import type { Context } from "@romacode/plugin/effect/plugin"
//!   import { Effect, Schema } from "effect"
//!   import path from "path"
//!   import { toolFailure } from "../runtime.js"
//!   import { ToolSearch } from "../search.js"
//!   import { FileSystem } from "../../filesystem.js"
//!   import { Location } from "../../location.js"
//!   import { FileAccess } from "../../file-access.js"
//!   import { Ripgrep } from "../../ripgrep.js"
//!   import { RelativePath } from "../../schema.js"
//!   import { Permission } from "../../permission.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::path::{Path, PathBuf};

/// Tool name (TypeScript: `name`).
pub const NAME: &str = "glob";

/// The default search limit (TypeScript: `FileSystem.DEFAULT_SEARCH_LIMIT`).
pub const DEFAULT_SEARCH_LIMIT: usize = 100;

/// Parameter schema descriptions (TypeScript: the `.annotate` descriptions).
pub const PARAM_DESCRIPTIONS: [(&str, &str); 4] = [
    ("pattern", "Glob pattern to match files against"),
    (
        "path",
        "Directory to search. Defaults to the current working directory.",
    ),
    ("hidden", "Include hidden files and directories (default: false)."),
    (
        "limit",
        "Maximum number of matching files to return (default: 100)",
    ),
];

/// Tool input (TypeScript: `Input`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Input {
    pub pattern: String,
    pub path: Option<String>,
    pub hidden: Option<bool>,
    pub limit: Option<usize>,
}

/// One matching entry (TypeScript: `FileSystem.Entry`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Entry {
    /// Location-relative path.
    pub path: String,
}

/// Tool output (TypeScript: `Output`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Output {
    pub entries: Vec<Entry>,
    pub truncated: bool,
}

/// Execution failure (TypeScript: `ToolFailure`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolFailure {
    pub message: String,
}

/// Search failure kinds (TypeScript: the `Ripgrep.*` errors).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchError {
    InvalidGlob { message: String },
    NotADirectory { path: String },
    Failed { message: String },
}

/// Format raw search results into the concise line-oriented output models
/// expect (TypeScript: `toModelContent`).
pub fn toModelContent(entries: &[Entry], truncated: bool) -> String {
    let mut lines: Vec<String> = if entries.is_empty() {
        vec!["No files found".to_string()]
    } else {
        entries.iter().map(|entry| entry.path.clone()).collect()
    };
    if truncated {
        lines.push(String::new());
        lines.push(format!(
            "(Results are truncated: showing first {} results. Consider using a more specific path or pattern.)",
            entries.len()
        ));
    }
    lines.join("\n")
}

/// Whether the pattern is a valid glob (TypeScript: `Ripgrep.InvalidGlobError`
/// detection). A glob supports `*`, `?`, `[...]`, and `**`; unbalanced
/// brackets are invalid.
pub fn validateGlob(pattern: &str) -> Result<(), SearchError> {
    let mut depth = 0usize;
    for character in pattern.chars() {
        match character {
            '[' => depth += 1,
            ']' => {
                if depth == 0 {
                    return Err(SearchError::InvalidGlob {
                        message: format!("unmatched ']' in {pattern}"),
                    });
                }
                depth -= 1;
            }
            _ => {}
        }
    }
    if depth > 0 {
        return Err(SearchError::InvalidGlob {
            message: format!("unmatched '[' in {pattern}"),
        });
    }
    Ok(())
}

/// Glob match over one path using `*`, `?`, and `**` semantics
/// (TypeScript: the ripgrep glob pass).
pub fn globMatches(pattern: &str, path: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let path: Vec<char> = path.chars().collect();
    globMatch(&pattern, &path)
}

fn globMatch(pattern: &[char], text: &[char]) -> bool {
    // Iterative two-pointer glob with `**` support.
    let (mut p, mut t) = (0usize, 0usize);
    let (mut star_p, mut star_t) = (usize::MAX, 0usize);
    while t < text.len() {
        if p < pattern.len() && (pattern[p] == '?' || pattern[p] == text[t]) {
            p += 1;
            t += 1;
        } else if p < pattern.len() && pattern[p] == '*' {
            let double = pattern.get(p + 1) == Some(&'*');
            if double {
                // `**` matches any number of path segments; treat as a
                // multi-star wildcard that may skip `/`.
                star_p = p;
                star_t = t;
                p += 2;
                if p < pattern.len() && pattern[p] == '/' {
                    p += 1;
                }
            } else {
                star_p = p;
                star_t = t;
                p += 1;
            }
        } else if star_p != usize::MAX {
            t = star_t + 1;
            star_t = t;
            p = if pattern.get(star_p + 1) == Some(&'*') {
                star_p + 3.min(pattern.len())
            } else {
                star_p + 1
            };
            if p <= pattern.len() && pattern.get(star_p) == Some(&'*') {
                p = star_p + 1;
            }
        } else {
            return false;
        }
    }
    while p < pattern.len() && pattern[p] == '*' {
        p += 1;
        if pattern.get(p) == Some(&'*') {
            p += 1;
            if pattern.get(p) == Some(&'/') {
                p += 1;
            }
        }
    }
    p == pattern.len()
}

/// Walks a directory collecting files up to a limit
/// (TypeScript: the `ripgrep.glob` bounded call).
pub fn search(root: &Path, pattern: &str, hidden: bool, limit: usize) -> Result<Output, SearchError> {
    validateGlob(pattern)?;
    if !root.is_dir() {
        return Err(SearchError::NotADirectory {
            path: root.to_string_lossy().into_owned(),
        });
    }
    let mut entries: Vec<Entry> = Vec::new();
    let mut truncated = false;
    let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(directory) = stack.pop() {
        let Ok(children) = std::fs::read_dir(&directory) else {
            continue;
        };
        for child in children.flatten() {
            let path = child.path();
            let name = child.file_name().to_string_lossy().into_owned();
            if !hidden && name.starts_with('.') {
                continue;
            }
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if let Ok(relative) = path.strip_prefix(root) {
                let rendered = relative.to_string_lossy().replace('\\', "/");
                if globMatches(pattern, &rendered) {
                    if entries.len() >= limit {
                        truncated = true;
                        break;
                    }
                    entries.push(Entry {
                        path: rendered,
                    });
                }
            }
        }
        if truncated {
            break;
        }
    }
    Ok(Output { entries, truncated })
}

/// Location-relative rendering of an absolute match
/// (TypeScript: the `path.relative(location.directory, ...)` pass).
pub fn toRelative(location_directory: &str, root: &Path, entry_path: &str) -> String {
    let absolute = root.join(entry_path);
    match std::path::absolute(&absolute) {
        Ok(absolute) => match Path::new(location_directory)
            .canonicalize()
            .ok()
            .and_then(|base| absolute.strip_prefix(base).ok())
            .or_else(|| absolute.strip_prefix(location_directory).ok())
        {
            Some(relative) => relative.to_string_lossy().replace('\\', "/"),
            None => absolute.to_string_lossy().into_owned(),
        },
        Err(_) => absolute.to_string_lossy().into_owned(),
    }
}
