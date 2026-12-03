//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool/plugin/edit.ts`.
//!
//! Model-facing exact-edit leaf. Matches `oldString` against the LF view the
//! read tool shows the model, then maps offsets back to the source, so CRLF
//! and mixed line endings neither block matches nor leak into untouched
//! regions. Falls back through exact, typographic-normalized, and trailing-
//! whitespace-tolerant matching; replacement line endings follow the matched
//! region (an LCS alignment reuses kept lines' endings). Includes the miss
//! hint that votes the closest lines by whitespace-insensitive equality.
//!
//! Original imports:
//!   import type { Context } from "@romacode/plugin/effect/plugin"
//!   import { ToolFailure } from "@romacode/ai/effect"
//!   import { Effect, Schema } from "effect"
//!   import { Flag } from "../../flag.js"
//!   import { toolFailure } from "../runtime.js"
//!   import { FileMutation } from "../../file-mutation.js"
//!   import { FileWrite } from "../../file-write.js"
//!   import { Permission } from "../../permission.js"
//!   import { fileDiff } from "./file-diff.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Tool name (TypeScript: `name`).
pub const NAME: &str = "edit";

/// Parameter schema descriptions (TypeScript: the `.annotate` descriptions).
pub const PARAM_DESCRIPTIONS: [(&str, &str); 4] = [
    ("path", "File to edit"),
    ("oldString", "Exact text to find and replace"),
    (
        "newString",
        "Text to replace oldString with (must differ from oldString)",
    ),
    (
        "replaceAll",
        "Whether to replace every occurrence of oldString. When false, oldString must match exactly once. Defaults to false.",
    ),
];

/// Tool input (TypeScript: `Input`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Input {
    pub path: String,
    pub oldString: String,
    pub newString: String,
    pub replaceAll: Option<bool>,
}

/// Tool output (TypeScript: `Output = Schema.String`).
pub type Output = String;

/// Full-tool description (TypeScript: the `description` string).
pub const DESCRIPTION: &str = "Edit the contents of a file by finding and replacing exact text. When editing text from Read output, preserve the exact indentation (tabs or spaces) and omit the line-number prefix, such as `1: `. Never include the prefix in oldString or newString. Write line breaks as \\n; the file's existing CRLF or LF line endings are matched and preserved. To change line endings themselves, make oldString and newString differ only in \\r; that edit applies to the exact bytes. If there is no exact match, the edit retries while ignoring typographic quote, dash, and space variants, then trailing whitespace on each line. The edit fails if oldString is not found. By default, oldString must identify a UNIQUE location. Multiple matches FAIL unless replaceAll is true. Add more surrounding context to disambiguate, or set replaceAll to true to replace every occurrence. Use replaceAll when the change should apply to every occurrence, such as renaming a variable.";

/// Code Mode description (TypeScript: the pinned codemode description).
pub const CODEMODE_DESCRIPTION: &str = "Edit a file by replacing `oldString` with `newString` (must differ). Preserve exact indentation without line-number prefixes. Use `\\n` for line breaks; existing LF/CRLF endings are preserved unless `oldString` and `newString` differ only in `\\r`. `oldString` must match once unless `replaceAll` is true; add context to disambiguate.";

/// Execution failure (TypeScript: `ToolFailure`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolFailure {
    pub message: String,
}

/// The tool result (TypeScript: the execute return).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolResult {
    pub output: Output,
    /// File diffs recorded as metadata (TypeScript: `metadata.files`).
    pub files: Vec<FileDiffInfo>,
}

/// One file diff (TypeScript: `FileDiff.Info` via `fileDiff`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileDiffInfo {
    pub file: String,
    pub status: String,
    pub patch: String,
}

const CRLF: &str = "\r\n";

/// A byte span inside the source (TypeScript: `Match`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Match {
    pub start: usize,
    pub end: usize,
}

/// Normalizes typographic quote, dash and space variants to their ASCII
/// forms (TypeScript: `normalizeForMatch`).
pub fn normalizeForMatch(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}' => out.push('\''),
            '\u{201C}' | '\u{201D}' | '\u{201E}' | '\u{201F}' => out.push('"'),
            '\u{2010}' | '\u{2011}' | '\u{2012}' | '\u{2013}' | '\u{2014}' | '\u{2015}' | '\u{2212}' => {
                out.push('-')
            }
            '\u{00A0}' | '\u{2002}' | '\u{2003}' | '\u{2004}' | '\u{2005}' | '\u{2006}' | '\u{2007}'
            | '\u{2008}' | '\u{2009}' | '\u{200A}' | '\u{202F}' | '\u{205F}' | '\u{3000}' => out.push(' '),
            _ => out.push(character),
        }
    }
    out
}

/// Every byte span where `search` occurs (TypeScript: `findOccurrences`).
pub fn findOccurrences(content: &str, search: &str) -> Vec<Match> {
    let mut result = Vec::new();
    if search.is_empty() {
        return result;
    }
    let mut offset = 0;
    while let Some(found) = content[offset..].find(search) {
        let start = offset + found;
        result.push(Match {
            start,
            end: start + search.len(),
        });
        offset = start + search.len();
    }
    result
}

/// Byte spans where a multi-line search matches, tolerant of trailing
/// whitespace per line (TypeScript: `findLineOccurrences`).
pub fn findLineOccurrences(content: &str, search: &str) -> Vec<Match> {
    let trailing_newline = search.ends_with('\n');
    let mut expected: Vec<&str> = search.split('\n').collect();
    if trailing_newline {
        expected.pop();
    }
    // Walk lines with byte offsets.
    let mut lines: Vec<(usize, usize, &str, bool)> = Vec::new();
    let mut offset = 0usize;
    for segment in content.split_inclusive('\n') {
        let newline = segment.ends_with('\n');
        let text = if newline { &segment[..segment.len() - 1] } else { segment };
        let text = if text.ends_with('\r') { &text[..text.len() - 1] } else { text };
        lines.push((offset, offset + segment.len(), text, newline));
        offset += segment.len();
    }
    let mut candidates: Vec<Match> = Vec::new();
    for index in 0..lines.len() {
        if index + expected.len() > lines.len() {
            break;
        }
        let window = &lines[index..index + expected.len()];
        if window
            .iter()
            .zip(expected.iter())
            .all(|((_, _, text, _), expected)| normalizeForMatch(text.trim_end()) == normalizeForMatch(expected.trim_end()))
        {
            let first = window.first().expect("window non-empty");
            let last = window.last().expect("window non-empty");
            if trailing_newline && !last.3 {
                continue;
            }
            candidates.push(Match {
                start: first.0,
                end: if trailing_newline { last.1 } else { first.0 + last.2.len() },
            });
        }
    }
    // Drop overlapping candidates, keeping the earlier one.
    let mut result: Vec<Match> = Vec::new();
    for candidate in candidates {
        if result
            .iter()
            .any(|kept| kept.end > candidate.start && kept.start < candidate.end)
        {
            continue;
        }
        result.push(candidate);
    }
    result
}

/// The dominant line ending in text, or fallback when there is none
/// (TypeScript: `lineEnding`).
pub fn lineEnding(text: &str, fallback: &str) -> String {
    let crlf_count = text.matches(CRLF).count();
    let lf_count = text.matches('\n').count() - crlf_count;
    if crlf_count == lf_count {
        fallback.to_string()
    } else if crlf_count > lf_count {
        CRLF.to_string()
    } else {
        "\n".to_string()
    }
}

/// For each line of `after`, the index of the `before` line it keeps (longest
/// common subsequence) or, between kept lines, the line it takes the place
/// of; `None` for lines with no counterpart (TypeScript: `alignLines`).
pub fn alignLines(before: &[&str], after: &[&str]) -> Vec<Option<usize>> {
    let width = after.len() + 1;
    let mut table = vec![0u32; (before.len() + 1) * width];
    for i in (0..before.len()).rev() {
        for j in (0..after.len()).rev() {
            table[i * width + j] = if before[i] == after[j] {
                table[(i + 1) * width + j + 1] + 1
            } else {
                table[(i + 1) * width + j].max(table[i * width + j + 1])
            };
        }
    }
    let mut result: Vec<Option<usize>> = vec![None; after.len()];
    let mut gap_before: Vec<usize> = Vec::new();
    let mut gap_after: Vec<usize> = Vec::new();
    let mut flush = |result: &mut Vec<Option<usize>>,
                     gap_before: &mut Vec<usize>,
                     gap_after: &mut Vec<usize>| {
        for (position, j) in gap_after.iter().enumerate() {
            if let Some(before_index) = gap_before.get(position) {
                result[*j] = Some(*before_index);
            }
        }
        gap_before.clear();
        gap_after.clear();
    };
    let mut i = 0usize;
    let mut j = 0usize;
    while i < before.len() && j < after.len() {
        if before[i] == after[j] {
            flush(&mut result, &mut gap_before, &mut gap_after);
            result[j] = Some(i);
            i += 1;
            j += 1;
            continue;
        }
        if table[(i + 1) * width + j] >= table[i * width + j + 1] {
            gap_before.push(i);
            i += 1;
        } else {
            gap_after.push(j);
            j += 1;
        }
    }
    while i < before.len() {
        gap_before.push(i);
        i += 1;
    }
    while j < after.len() {
        gap_after.push(j);
        j += 1;
    }
    flush(&mut result, &mut gap_before, &mut gap_after);
    result
}

/// Joins the replacement's lines with line endings taken from the matched
/// source region. A replacement line that keeps a region line (longest common
/// subsequence, compared like the trailing-whitespace tier) reuses that
/// line's ending; a line that changes in place reuses the ending of the line
/// it replaces; only lines beyond those take `fallback`. Unchanged context
/// inside a match therefore keeps its bytes even in a mixed-ending file
/// (TypeScript: `withRegionEndings`).
pub fn withRegionEndings(region: &str, replacement: &str, fallback: &str) -> String {
    let before: Vec<&str> = regex_split_lines(region);
    let endings: Vec<String> = collectLineEndings(region);
    let after: Vec<&str> = replacement.split('\n').collect();
    let key = |line: &str| normalizeForMatch(line.trim_end());
    let before_keys: Vec<String> = before.iter().map(|line| key(line)).collect();
    let after_keys: Vec<String> = after.iter().map(|line| key(line)).collect();
    let before_refs: Vec<&str> = before_keys.iter().map(String::as_str).collect();
    let after_refs: Vec<&str> = after_keys.iter().map(String::as_str).collect();
    let source = alignLines(&before_refs, &after_refs);
    let mut out = String::with_capacity(replacement.len() + endings.len());
    for (index, line) in after.iter().enumerate() {
        out.push_str(line);
        if index == after.len() - 1 {
            break;
        }
        match source.get(index).copied().flatten().and_then(|position| endings.get(position)) {
            Some(ending) => out.push_str(ending),
            None => out.push_str(fallback),
        }
    }
    out
}

/// Splits on `\r?\n` (TypeScript: `region.split(/\r?\n/)`).
fn regex_split_lines(text: &str) -> Vec<&str> {
    // Split at every \n, trimming a trailing \r from each piece.
    let mut parts: Vec<&str> = Vec::new();
    let mut start = 0usize;
    let bytes = text.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] == b'\n' {
            let mut end = index;
            if end > start && bytes[end - 1] == b'\r' {
                end -= 1;
            }
            parts.push(&text[start..end]);
            start = index + 1;
        }
        index += 1;
    }
    parts.push(&text[start..]);
    parts
}

/// Collects every `\r?\n` in order (TypeScript: the `endings` matchAll).
fn collectLineEndings(text: &str) -> Vec<String> {
    let mut endings = Vec::new();
    let bytes = text.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] == b'\r' && bytes.get(index + 1) == Some(&b'\n') {
            endings.push("\r\n".to_string());
            index += 2;
        } else if bytes[index] == b'\n' {
            endings.push("\n".to_string());
            index += 1;
        } else {
            index += 1;
        }
    }
    endings
}

/// The match result over the LF view (TypeScript: `matchView`).
pub struct MatchView {
    pub matches: Vec<Match>,
    /// Builds the replacement bytes for one matched region.
    pub replacement: String,
}

/// Matches against the LF view Read shows the model, then maps offsets back
/// to the source, so CRLF and mixed line endings neither block matches nor
/// leak into untouched regions (TypeScript: `matchView`).
pub fn matchView(source: &str, oldString: &str, newString: &str) -> MatchView {
    let view = source.replace(CRLF, "\n");
    // Offsets of each removed \r, adjusted so view offsets map to source
    // offsets (TypeScript: `removed`).
    let mut removed: Vec<usize> = Vec::new();
    {
        let bytes = source.as_bytes();
        let mut index = 0usize;
        let mut order = 0usize;
        while index < bytes.len() {
            if bytes[index] == b'\r' && bytes.get(index + 1) == Some(&b'\n') {
                removed.push(index - order);
                order += 1;
                index += 2;
            } else {
                index += 1;
            }
        }
    }
    let file_ending = lineEnding(source, "\n");
    let search = oldString.replace(CRLF, "\n");
    let replacement = newString.replace(CRLF, "\n");
    let exact = findOccurrences(&view, &search);
    // These one-to-one mappings preserve offsets into the LF view.
    let unicode = if exact.is_empty() {
        findOccurrences(&normalizeForMatch(&view), &normalizeForMatch(&search))
    } else {
        Vec::new()
    };
    let trailing = if exact.is_empty() && unicode.is_empty() {
        findLineOccurrences(&view, &search)
    } else {
        Vec::new()
    };
    let selected = if !exact.is_empty() {
        exact
    } else if !unicode.is_empty() {
        unicode
    } else {
        trailing
    };
    let matches: Vec<Match> = selected
        .iter()
        .map(|match_| Match {
            start: match_.start + countBefore(&removed, match_.start),
            end: match_.end + countBefore(&removed, match_.end),
        })
        .collect();
    // The replacement text, computed per region ending rules.
    let built = if matches.is_empty() {
        replacement.clone()
    } else {
        let first = matches[0];
        let region = &source[first.start.min(source.len())..first.end.min(source.len())];
        withRegionEndings(region, &replacement, &file_ending)
    };
    MatchView {
        matches,
        replacement: built,
    }
}

/// Number of sorted positions strictly before offset
/// (TypeScript: `countBefore`).
pub fn countBefore(positions: &[usize], offset: usize) -> usize {
    let mut low = 0usize;
    let mut high = positions.len();
    while low < high {
        let middle = (low + high) / 2;
        if positions[middle] < offset {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    low
}

const HINT_LINES: usize = 12;
const HINT_LINE_LENGTH: usize = 200;

/// A short hint for an oldString miss, so the next attempt can succeed
/// without rereading the file: newString is already there (often an edit
/// that already applied), or the lines closest to oldString, numbered like
/// Read output. Lines vote for where oldString starts when they match
/// ignoring all whitespace; at least half must agree. Only the span from the
/// first to the last line that matched is shown, so padding oldString cannot
/// reveal the lines after it (TypeScript: `missHint`).
pub fn missHint(source: &str, oldString: &str, newString: &str) -> Option<String> {
    let view = source.replace(CRLF, "\n");
    let replacement = newString.replace(CRLF, "\n");
    if replacement.trim().chars().count() >= 20
        && normalizeForMatch(&view).contains(&normalizeForMatch(&replacement))
    {
        return Some("newString is already in the file, so this edit may already be applied.".to_string());
    }
    let key = |line: &str| {
        normalizeForMatch(line)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    let distinct = |line: &str| line.chars().any(|character| character.is_alphanumeric());
    let lines: Vec<&str> = view.split('\n').collect();
    let search: Vec<&str> = oldString.replace(CRLF, "\n").split('\n').collect();
    let mut positions: std::collections::BTreeMap<String, Vec<usize>> = std::collections::BTreeMap::new();
    for (index, line) in lines.iter().enumerate() {
        let value = key(line);
        if !distinct(&value) {
            continue;
        }
        positions.entry(value).or_default().push(index);
    }
    let mut votes: std::collections::BTreeMap<isize, usize> = std::collections::BTreeMap::new();
    let mut wanted = 0usize;
    for (offset, line) in search.iter().enumerate() {
        let value = key(line);
        if !distinct(&value) {
            continue;
        }
        wanted += 1;
        if let Some(found) = positions.get(&value) {
            for index in found {
                *votes.entry(*index as isize - offset as isize).or_default() += 1;
            }
        }
    }
    let (start, count) = votes
        .iter()
        .max_by_key(|(_, count)| **count)
        .map(|(start, count)| (*start, *count))
        .unwrap_or((0, 0));
    if count == 0 || count * 2 < wanted {
        return None;
    }
    let mut matched: Vec<usize> = Vec::new();
    for (offset, line) in search.iter().enumerate() {
        let value = key(line);
        let index = start + offset as isize;
        if !value.is_empty()
            && index >= 0
            && (index as usize) < lines.len()
            && key(lines[index as usize]) == value
        {
            matched.push(index as usize);
        }
    }
    let from = *matched.first()?;
    let to = (*matched.last()? + 1).min(from + HINT_LINES);
    let mut hint = vec!["The closest lines in the file:".to_string()];
    for (position, line) in lines[from..to].iter().enumerate() {
        let rendered = if line.chars().count() > HINT_LINE_LENGTH {
            let cut: String = line.chars().take(HINT_LINE_LENGTH).collect();
            format!("{cut}\u{2026}")
        } else {
            (*line).to_string()
        };
        hint.push(format!("{}: {rendered}", from + position + 1));
    }
    Some(hint.join("\n"))
}

/// Builds the not-found failure, including the hint when the file is readable
/// (TypeScript: the replacements === 0 branch).
pub fn notFoundFailure(path: &str, hint: Option<String>) -> ToolFailure {
    let mut message = format!(
        "Could not find oldString in {path}. It must match exactly, including whitespace and indentation."
    );
    if let Some(hint) = hint {
        message.push_str(&format!("\n\n{hint}"));
    }
    ToolFailure { message }
}

/// Builds the ambiguous-match failure (TypeScript: the replacements > 1
/// branch).
pub fn ambiguousFailure(path: &str, replacements: usize) -> ToolFailure {
    ToolFailure {
        message: format!(
            "Found {replacements} matches for oldString, but expected exactly one. Add more surrounding context to make oldString unique, or set replaceAll to true to replace every occurrence."
        ),
    }
}

/// Builds the no-op failure (TypeScript: the replaced === source branch).
pub fn noChangesFailure(path: &str, endings_only: bool) -> ToolFailure {
    ToolFailure {
        message: if endings_only {
            format!("No changes to apply: {path} already has those line endings.")
        } else {
            format!(
                "No changes to apply: the edit leaves {path} unchanged. Line endings follow the file; to change them, write \\r explicitly in oldString or newString."
            )
        },
    }
}

/// Whether the two strings differ only in `\r`, asking to change line
/// endings themselves (TypeScript: `endingsOnly`).
pub fn endingsOnly(oldString: &str, newString: &str) -> bool {
    oldString.replace('\r', "") == newString.replace('\r', "")
}

/// Applies one edit to a source string (TypeScript: the `execute` body).
/// Returns the new text, the number of replacements, or the failure.
pub fn apply(source: &str, input: &Input) -> Result<(String, usize), ToolFailure> {
    if input.oldString == input.newString {
        return Err(ToolFailure {
            message: "No changes to apply: oldString and newString are identical.".to_string(),
        });
    }
    if input.oldString.is_empty() {
        return Err(ToolFailure {
            message: "oldString must not be empty. Use write to create or overwrite a file.".to_string(),
        });
    }
    let (matches, replacement_for) = if endingsOnly(&input.oldString, &input.newString) {
        (
            findOccurrences(source, &input.oldString),
            input.newString.clone(),
        )
    } else {
        let view = matchView(source, &input.oldString, &input.newString);
        (view.matches, view.replacement)
    };
    let replacements = matches.len();
    let selected: Vec<Match> = if input.replaceAll == Some(true) {
        matches.clone()
    } else {
        matches.iter().take(1).copied().collect()
    };
    // Stitch the replaced text from unselected gaps and replacements.
    let mut out = String::with_capacity(source.len());
    let mut cursor = 0usize;
    for (index, match_) in selected.iter().enumerate() {
        let _ = index;
        out.push_str(&source[cursor..match_.start]);
        // Per-match replacement: the endings rule uses the matched region.
        let region = &source[match_.start..match_.end];
        let piece = if endingsOnly(&input.oldString, &input.newString) {
            input.newString.clone()
        } else {
            withRegionEndings(region, &input.newString.replace(CRLF, "\n"), &lineEnding(region, &lineEnding(source, "\n")))
        };
        out.push_str(&piece);
        cursor = match_.end;
    }
    out.push_str(&source[cursor..]);
    Ok((out, replacements))
}

/// Deferred edit behavior and UX integrations remain visible at the
/// model-facing seam.
/// TODO: Publish watcher/file-edit events after watcher integration exists.
/// TODO: Add snapshots / undo after design exists.
/// TODO: Add LSP notification and diagnostics after LSP runtime exists.
