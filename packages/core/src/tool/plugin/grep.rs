//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool/plugin/grep.ts`.
//!
//! The `grep` tool: content search backed by the ripgrep runtime with literal
//! or regex patterns, glob include filters, case-sensitivity control, and a
//! bounded result limit. Renders matches as `path:` blocks with `Line N:`
//! previews, clipping the whole output to the configured byte budget and
//! appending a truncation notice.
//!
//! Original imports:
//!   import type { Context } from "@romacode/plugin/effect/plugin"
//!   import { ToolFailure } from "@romacode/ai/effect"
//!   import { Effect, Schema } from "effect"
//!   import path from "path"
//!   import { Config } from "../../config.js"
//!   import { FileSystem } from "../../filesystem.js"
//!   import { Location } from "../../location.js"
//!   import { FileAccess } from "../../file-access.js"
//!   import { Permission } from "../../permission.js"
//!   import { Ripgrep } from "../../ripgrep.js"
//!   import { ToolOutput } from "../../tool-output.js"
//!   import { RelativePath } from "../../schema.js"
//!   import { ToolSearch } from "../search.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::path::Path;

/// Tool name (TypeScript: `name`).
pub const NAME: &str = "grep";

/// The default search limit (TypeScript: `FileSystem.DEFAULT_SEARCH_LIMIT`).
pub const DEFAULT_SEARCH_LIMIT: usize = 100;

/// The tool-output byte budget (TypeScript: `ToolOutput.MAX_BYTES`).
pub const MAX_BYTES: usize = 64 * 1024;

/// The longest a previewed line may run before it is cut to a window around
/// its first match (TypeScript: `Ripgrep.MAX_LINE_CHARS`).
pub const MAX_LINE_CHARS: usize = 250;

/// Submatches shown per line before the count note switches to `N+`
/// (TypeScript: `Ripgrep.MAX_SUBMATCHES`).
pub const MAX_SUBMATCHES: usize = 5;

/// Parameter schema descriptions (TypeScript: the `.annotate` descriptions).
pub const PARAM_DESCRIPTIONS: [(&str, &str); 6] = [
    ("pattern", "Regular expression or literal text to match in file contents."),
    ("path", "File or directory to search. Defaults to the current working directory."),
    ("include", "Glob pattern to filter files (for example, \"*.js\" or \"*.{ts,tsx}\")"),
    ("literal", "Treat `pattern` as exact text instead of a regular expression (default: false)."),
    ("caseSensitive", "Use case-sensitive matching (default: true)."),
    ("limit", "Maximum number of matching lines to return (default: 100)"),
];

/// Tool input (TypeScript: `Input`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Input {
    pub pattern: String,
    pub path: Option<String>,
    pub include: Option<String>,
    pub literal: Option<bool>,
    pub caseSensitive: Option<bool>,
    pub limit: Option<usize>,
}

/// One file entry (TypeScript: `FileSystem.Entry`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Entry {
    pub path: String,
}

/// One match (TypeScript: `FileSystem.Match`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Match {
    pub entry: Entry,
    pub line: usize,
    pub text: String,
    /// Byte spans of each submatch inside `text`.
    pub submatches: Vec<(usize, usize)>,
}

/// Tool output (TypeScript: `Output`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Output {
    pub matches: Vec<Match>,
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
    InvalidPattern { message: String },
    Failed { message: String },
}

/// A line longer than the limit is previewed as a window around its first
/// match, which can hide the others (TypeScript: `note`).
pub fn note(match_: &Match) -> String {
    let count = match_.submatches.len();
    if count < 2 || match_.text.len() <= MAX_LINE_CHARS {
        return String::new();
    }
    if count < MAX_SUBMATCHES {
        format!(" ({count} matches, showing the first)")
    } else {
        format!(" ({count}+ matches, showing the first)")
    }
}

/// The truncation notice (TypeScript: `notice`).
pub fn notice(shown: usize) -> String {
    format!(
        "(Results are truncated: showing first {shown} results. Consider using a more specific path or pattern.)"
    )
}

/// Renders matches under a byte budget, leaving room for the truncation
/// notice (TypeScript: `render`).
pub fn render(matches: &[Match], truncated: bool, max_bytes: usize) -> Rendered {
    let mut lines: Vec<String> = if matches.is_empty() {
        vec!["No matches found".to_string()]
    } else {
        vec![format!("Found {} matches", matches.len())]
    };
    let notice_bytes = format!("\n\n{}", notice(matches.len())).len();
    let budget = max_bytes.saturating_sub(notice_bytes);
    let mut bytes = lines[0].len();
    let mut current = String::new();
    let mut shown = 0usize;
    for match_ in matches {
        let mut next: Vec<String> = Vec::new();
        if current != match_.entry.path {
            if !current.is_empty() {
                next.push(String::new());
            }
            next.push(format!("{}:", match_.entry.path));
        }
        next.push(format!("  Line {}{}: {}", match_.line, note(match_), match_.text));
        let size: usize = next.iter().map(|line| line.len() + 1).sum();
        if bytes + size > budget {
            break;
        }
        bytes += size;
        lines.extend(next);
        current = match_.entry.path.clone();
        shown += 1;
    }
    let cut = truncated || shown < matches.len();
    if cut {
        lines.push(String::new());
        lines.push(notice(shown));
    }
    Rendered {
        content: lines.join("\n"),
        truncated: cut,
    }
}

/// The render result (TypeScript: the `render` return).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rendered {
    pub content: String,
    pub truncated: bool,
}

/// Format raw search matches into concise model content
/// (TypeScript: `toModelContent`).
pub fn toModelContent(matches: &[Match], truncated: bool) -> String {
    render(matches, truncated, MAX_BYTES).content
}

/// Whether a pattern is a valid regular expression under the supported
/// syntax subset (TypeScript: `Ripgrep.InvalidPatternError`). Rejects
/// unbalanced groups and character classes; empty patterns are invalid.
pub fn validatePattern(pattern: &str, literal: bool) -> Result<(), SearchError> {
    if pattern.is_empty() {
        return Err(SearchError::InvalidPattern {
            message: "Pattern must not be empty".to_string(),
        });
    }
    if literal {
        return Ok(());
    }
    let mut depth = 0usize;
    let mut class_depth = 0usize;
    let mut escaped = false;
    for character in pattern.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        match character {
            '\\' => escaped = true,
            '(' => depth += 1,
            ')' => {
                if depth == 0 {
                    return Err(SearchError::InvalidPattern {
                        message: format!("unmatched ')' in {pattern}"),
                    });
                }
                depth -= 1;
            }
            '[' => class_depth += 1,
            ']' => {
                class_depth = class_depth.saturating_sub(1);
            }
            _ => {}
        }
    }
    if depth > 0 {
        return Err(SearchError::InvalidPattern {
            message: format!("unclosed '(' in {pattern}"),
        });
    }
    if class_depth > 0 {
        return Err(SearchError::InvalidPattern {
            message: format!("unclosed '[' in {pattern}"),
        });
    }
    Ok(())
}

/// Whether one line matches the pattern (TypeScript: the ripgrep match pass).
pub fn lineMatches(line: &str, pattern: &str, literal: bool, case_sensitive: bool) -> Vec<(usize, usize)> {
    let (line, pattern) = if case_sensitive {
        (line.to_string(), pattern.to_string())
    } else {
        (line.to_lowercase(), pattern.to_lowercase())
    };
    let mut spans = Vec::new();
    if literal {
        let mut offset = 0;
        while let Some(found) = line[offset..].find(&pattern) {
            let start = offset + found;
            spans.push((start, start + pattern.len()));
            offset = start + pattern.len().max(1);
        }
        return spans;
    }
    // Minimal regex support: literal segments with a trailing `.*` wildcard
    // and `.` as single-character wildcard.
    matchRegex(&line, pattern, &mut spans);
    spans
}

/// Backtracking regex matcher over the supported subset
/// (`.` wildcard, `*`, `+`, `?` on the previous atom, literal runs).
fn matchRegex(line: &str, pattern: &str, spans: &mut Vec<(usize, usize)>) {
    let text: Vec<char> = line.chars().collect();
    let pat: Vec<char> = pattern.chars().collect();
    for start in 0..=text.len() {
        if let Some(end) = matchHere(&pat, &text[start..], start) {
            spans.push((start, end));
            break;
        }
    }
}

fn matchHere(pattern: &[char], text: &[char], base: usize) -> Option<usize> {
    if pattern.is_empty() {
        return Some(base);
    }
    if pattern.len() >= 2 && pattern[1] == '*' {
        // Greedy `*`.
        let mut count = 0usize;
        while count < text.len() && (pattern[0] == '.' || pattern[0] == text[count]) {
            count += 1;
        }
        while count > 0 {
            if let Some(end) = matchHere(&pattern[2..], &text[count..], base + count) {
                return Some(end);
            }
            count -= 1;
        }
        return matchHere(&pattern[2..], text, base);
    }
    if pattern.len() >= 2 && pattern[1] == '+' {
        let mut count = 0usize;
        while count < text.len() && (pattern[0] == '.' || pattern[0] == text[count]) {
            count += 1;
        }
        while count >= 1 {
            if let Some(end) = matchHere(&pattern[2..], &text[count..], base + count) {
                return Some(end);
            }
            count -= 1;
        }
        return None;
    }
    if pattern.len() >= 2 && pattern[1] == '?' {
        if !text.is_empty() && (pattern[0] == '.' || pattern[0] == text[0]) {
            if let Some(end) = matchHere(&pattern[2..], &text[1..], base + 1) {
                return Some(end);
            }
        }
        return matchHere(&pattern[2..], text, base);
    }
    if !text.is_empty() && (pattern[0] == '.' || pattern[0] == text[0]) {
        return matchHere(&pattern[1..], &text[1..], base + 1);
    }
    None
}

/// Searches one file for matches (TypeScript: the `ripgrep.grep` pass).
pub fn searchFile(path: &Path, display: &str, input: &Input, limit: usize) -> Vec<Match> {
    let content = match std::fs::read_to_string(path) {
        Ok(content) => content,
        Err(_) => return Vec::new(),
    };
    let literal = input.literal.unwrap_or(false);
    let case_sensitive = input.caseSensitive.unwrap_or(true);
    let mut matches = Vec::new();
    for (index, line) in content.lines().enumerate() {
        let spans = lineMatches(line, &input.pattern, literal, case_sensitive);
        if spans.is_empty() {
            continue;
        }
        matches.push(Match {
            entry: Entry {
                path: display.to_string(),
            },
            line: index + 1,
            text: line.to_string(),
            submatches: spans,
        });
        if matches.len() >= limit {
            break;
        }
    }
    matches
}
