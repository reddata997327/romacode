//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/prompt/parse.ts`.
//!
//! Prompt-text parsing helpers: `file.md#L10-L20` line ranges and the leading
//! `/command arguments` split.
//!
// Original imports (mapped to crate modules):
//   (none - pure functions)

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// `parseFileLineRange(input)` result: the base text plus the optional range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileLineRange {
    pub base: String,
    pub lineRange: Option<LineRange>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineRange {
    pub startLine: u64,
    /// Present only when `end > start` (an open range keeps `None`).
    pub endLine: Option<u64>,
}

/// `parseFileLineRange(input)` - splits `path#start[-end]`. The `#` must not
/// be the first character (a leading hash is part of the path), and the
/// segment after it must match `/^(\d+)(?:-(\d*))?$/`.
pub fn parseFileLineRange(input: &str) -> FileLineRange {
    let hash = input.rfind('#');
    let Some(hash) = hash else {
        return FileLineRange { base: input.to_string(), lineRange: None };
    };
    if hash == 0 {
        return FileLineRange { base: input.to_string(), lineRange: None };
    }
    let segment = &input[hash + 1..];
    let (start, end) = match parse_range_segment(segment) {
        Some(range) => range,
        None => return FileLineRange { base: input.to_string(), lineRange: None },
    };
    let endLine = match end {
        // `match[2] && startLine < Number(match[2])` - an open `#10-` or a
        // non-increasing range leaves the end unset.
        Some(end) if start < end => Some(end),
        _ => None,
    };
    FileLineRange {
        base: input[..hash].to_string(),
        lineRange: Some(LineRange { startLine: start, endLine }),
    }
}

/// `/^(\d+)(?:-(\d*))?$/` - start digits, optional `-` plus optional digits.
fn parse_range_segment(segment: &str) -> Option<(u64, Option<u64>)> {
    let (start_str, end_str) = match segment.split_once('-') {
        Some((start, end)) => (start, Some(end)),
        None => (segment, None),
    };
    if start_str.is_empty() || !start_str.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let start: u64 = start_str.parse().ok()?;
    let end = match end_str {
        Some("") => None,
        Some(end) => {
            if end.is_empty() || !end.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            Some(end.parse::<u64>().ok()?)
        }
        None => None,
    };
    Some((start, end))
}

/// `stripFileLineRange(input)`.
pub fn stripFileLineRange(input: &str) -> String {
    parseFileLineRange(input).base
}

/// `parseSlashHead(text, separator?)` result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlashHead {
    pub name: String,
    pub arguments: String,
    /// Index just past the command name (the split point).
    pub end: usize,
}

/// `parseSlashHead(text, separator = /[ \t\n]/)` - splits a leading
/// `/command` off the text. `end` is the character index of the first
/// separator when present, or `text.length` for a bare command.
pub fn parseSlashHead(text: &str) -> Option<SlashHead> {
    parseSlashHeadWith(text, &[' ', '\t', '\n'])
}

pub fn parseSlashHeadWith(text: &str, separators: &[char]) -> Option<SlashHead> {
    if !text.starts_with('/') {
        return None;
    }
    let chars: Vec<char> = text.chars().collect();
    let rest: Vec<char> = chars[1..].to_vec();
    let end = rest.iter().position(|c| separators.contains(c));
    let Some(end) = end else {
        return Some(SlashHead { name: rest.into_iter().collect(), arguments: String::new(), end: chars.len() });
    };
    // TS: split = end + 1, name = text.slice(1, split), arguments =
    // text.slice(split + 1) - the separator char belongs to the name and the
    // character after it starts the arguments.
    let split = end + 1;
    let name: String = chars[1..1 + split].iter().collect();
    let arguments: String = if split + 1 < chars.len() {
        chars[split + 1..].iter().collect()
    } else {
        String::new()
    };
    Some(SlashHead { name, arguments, end: split })
}
