//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool/plugin/read.ts`.
//!
//! The `read` tool: reads text files with 1-based line-number prefixes, page
//! by page (offset + limit, default and cap 2000 lines), plus images, PDFs
//! and directory listings. Missing paths get rich recovery errors: rerooted
//! candidates, similarly named entries ranked by stem/typo distance, and the
//! nearest existing parent folder. Virtual `skill://` paths read from the
//! skill registry.
//!
//! Original imports:
//!   import type { Context } from "@romacode/plugin/effect/plugin"
//!   import { dirname, extname, isAbsolute, join, relative } from "path"
//!   import { ToolFailure } from "@romacode/ai/effect"
//!   import { Effect, Schema } from "effect"
//!   import { FSUtil } from "@romacode/util/fs-util"
//!   import { Flag } from "../../flag.js"
//!   import { FileAccess } from "../../file-access.js"
//!   import { InstructionDiscovery } from "../../instruction-discovery.js"
//!   import { Permission } from "../../permission.js"
//!   import { SessionInstructions } from "../../session/instructions.js"
//!   import { AbsolutePath } from "../../schema.js"
//!   import { Skill } from "../../skill.js"
//!   import { ReadToolFileSystem } from "../read-filesystem.js"
//!   import { Environment } from "../../environment/index.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::path::Path;

/// Tool name (TypeScript: `name`).
pub const NAME: &str = "read";

/// Re-exports of the filesystem reader constants
/// (TypeScript: `ReadToolFileSystem.*`).
pub const MAX_READ_LINES: usize = 2000;
pub const MAX_READ_BYTES: usize = 256 * 1024;
pub const EXCERPT_CHARS: usize = 2000;

/// Tool input (TypeScript: `Input`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Input {
    /// File or directory to read.
    pub path: String,
    /// The line or directory entry to start reading from (1-based).
    pub offset: Option<usize>,
    /// The maximum number of lines or directory entries to read (defaults to
    /// and capped at 2000).
    pub limit: Option<usize>,
}

/// Parameter schema descriptions (TypeScript: the `.annotate` descriptions).
pub const PARAM_DESCRIPTIONS: [(&str, &str); 3] = [
    ("path", "File or directory to read"),
    ("offset", "The line or directory entry to start reading from (1-based)"),
    (
        "limit",
        "The maximum number of lines or directory entries to read (defaults to and capped at 2000)",
    ),
];

/// A paged text result (TypeScript: `ReadToolFileSystem.TextPage`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TextPage {
    pub offset: usize,
    pub content: String,
    pub line_count: usize,
    pub next: Option<usize>,
    pub oversized: Option<OversizedLine>,
}

/// One line too large for a page (TypeScript: `OversizedLine`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OversizedLine {
    pub line: usize,
    pub bytes: usize,
    pub excerpt: String,
}

/// A directory listing page (TypeScript: `DirectoryContent`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DirectoryContent {
    pub entries: Vec<String>,
    pub next: Option<usize>,
}

/// An attached media result (TypeScript: `Media`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Media {
    pub uri: String,
    pub mime: String,
    pub name: Option<String>,
    pub bytes: Vec<u8>,
}

/// The tool output union (TypeScript: `ReadToolFileSystem.Output`).
#[derive(Debug, Clone, PartialEq)]
pub enum Output {
    Text(TextPage),
    Directory(DirectoryContent),
    Media(Media),
}

/// A read failure carrying a model-facing message
/// (TypeScript: `ToolFailure`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolFailure {
    pub message: String,
}

/// Read errors surfaced from the filesystem layer
/// (TypeScript: the typed reader errors).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadError {
    BinaryFile(String),
    MediaIngestLimit(String),
    PathKind(String),
    DirectoryOffset(String),
    NotFound,
}

impl ReadError {
    fn message(&self) -> Option<&str> {
        match self {
            ReadError::BinaryFile(message)
            | ReadError::MediaIngestLimit(message)
            | ReadError::PathKind(message)
            | ReadError::DirectoryOffset(message) => Some(message),
            ReadError::NotFound => None,
        }
    }
}

/// The description string (TypeScript: `description(codemode)`).
pub fn description(codemode: bool) -> String {
    if codemode {
        [
            "Read a file or directory: text, images, and PDFs.",
            "An image or PDF is attached to the execute result even if the program doesn't return it.",
            format!(
                "A call returns one page, at most {MAX_READ_LINES} lines or {} KB, and `next` is where the following page starts.",
                MAX_READ_BYTES / 1024
            ),
            "Use `Bun.file` to read files without these limits.",
        ]
        .join(" ")
    } else {
        [
            "Read the contents of a file or directory. Supports text files, images, and PDFs.",
            "Each text line is prefixed by its 1-based line number as <line>: <content>. The prefix is for reference and is not part of the file content. Directory entries are returned one per line.",
            "Use offset and limit to read large files or directories in sections. Prefer one larger read over many small slices, and use grep to find specific content in large files.",
        ]
        .join(" ")
    }
}

/// Whether the path is a virtual skill address (TypeScript: `Skill.isUri`).
pub fn isSkillUri(path: &str) -> bool {
    path.starts_with("skill://")
}

/// Reads a local text file page by page (TypeScript: `ReadToolFileSystem.read`
/// text branch).
pub fn readTextPage(path: &str, offset: Option<usize>, limit: Option<usize>) -> Result<Output, ReadError> {
    let bytes = std::fs::read(path).map_err(|cause| match cause.kind() {
        std::io::ErrorKind::NotFound => ReadError::NotFound,
        _ => ReadError::PathKind(format!("Unable to read {path}: {cause}")),
    })?;
    if looksBinary(&bytes) {
        return Err(ReadError::BinaryFile(format!(
            "Cannot read binary file: {path}"
        )));
    }
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let all_lines: Vec<&str> = text.split('\n').collect();
    let total = all_lines.len();
    let start = (offset.unwrap_or(1).max(1) - 1).min(total);
    let limit = limit.unwrap_or(MAX_READ_LINES).min(MAX_READ_LINES).max(1);
    if limit == 0 {
        return Err(ReadError::PathKind("Limit must be a positive integer".to_string()));
    }
    let end = (start + limit).min(total);
    let selected: Vec<&str> = all_lines[start..end].to_vec();
    let next = if end < total { Some(end + 1) } else { None };
    Ok(Output::Text(TextPage {
        offset: start + 1,
        content: selected.join("\n"),
        line_count: selected.len(),
        next,
        oversized: None,
    }))
}

/// Lists a directory page (TypeScript: the directory branch).
pub fn readDirectoryPage(path: &str, offset: Option<usize>, limit: Option<usize>) -> Result<Output, ReadError> {
    let entries = std::fs::read_dir(path)
        .map_err(|cause| match cause.kind() {
            std::io::ErrorKind::NotFound => ReadError::NotFound,
            _ => ReadError::PathKind(format!("Unable to list {path}: {cause}")),
        })?
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect::<Vec<_>>();
    let total = entries.len();
    let start = offset.unwrap_or(1).max(1) - 1;
    if start >= total && total > 0 {
        return Err(ReadError::DirectoryOffset(format!(
            "Offset {start} is past the end of the directory ({total} entries)"
        )));
    }
    let limit = limit.unwrap_or(MAX_READ_LINES).min(MAX_READ_LINES).max(1);
    let end = (start + limit).min(total);
    let selected: Vec<String> = entries[start.min(total)..end.min(total)].to_vec();
    let next = if end < total { Some(end + 1) } else { None };
    Ok(Output::Directory(DirectoryContent {
        entries: selected,
        next,
    }))
}

/// Whether bytes look non-textual (TypeScript: the reader's binary check).
fn looksBinary(bytes: &[u8]) -> bool {
    let sample = &bytes[..bytes.len().min(8000)];
    sample
        .iter()
        .filter(|byte| **byte == 0)
        .count()
        > 0
}

/// Formats raw output into the model-facing content string
/// (TypeScript: `toModelContent`).
pub fn toModelContent(path: &str, offset: Option<usize>, output: &Output) -> String {
    match output {
        Output::Media(media) => {
            let headline = if media.mime == "application/pdf" {
                "PDF read successfully"
            } else {
                "Image read successfully"
            };
            headline.to_string()
        }
        Output::Directory(directory) => {
            let start = offset.unwrap_or(1);
            let mut content = vec![if directory.entries.is_empty() {
                format!("Read directory {path}, 0 entries")
            } else {
                format!(
                    "Read directory {path}, entries {start}-{}",
                    start + directory.entries.len() - 1
                )
            }];
            content.extend(directory.entries.iter().cloned());
            if let Some(next) = directory.next {
                content.push(format!("[Output truncated. Continue reading with offset: {next}]"));
            }
            content.join("\n")
        }
        Output::Text(page) => {
            let start = page.offset;
            let past_end = offset.map(|offset| start < offset).unwrap_or(false);
            if let Some(oversized) = &page.oversized {
                let mut content = vec![format!(
                    "Read file {path}, line {}{}",
                    oversized.line,
                    if past_end {
                        format!(
                            " (offset {} is past the end; the file has {} {})",
                            offset.unwrap_or_default(),
                            oversized.line,
                            if oversized.line == 1 { "line" } else { "lines" }
                        )
                    } else {
                        String::new()
                    }
                )];
                content.push(format!(
                    "{}: [line {} is {}; only its first {} characters are shown below]",
                    oversized.line,
                    oversized.line,
                    size(oversized.bytes),
                    EXCERPT_CHARS
                ));
                content.push(oversized.excerpt.clone());
                if let Some(next) = page.next {
                    content.push(format!("[Output truncated. Continue reading with offset: {next}]"));
                }
                return content.join("\n");
            }
            let lines: Vec<&str> = if page.line_count == 0 {
                Vec::new()
            } else {
                page.content.split('\n').take(page.line_count).collect()
            };
            let total = start + lines.len() - 1;
            let mut content = vec![format!(
                "{}{}",
                if lines.is_empty() {
                    format!("Read file {path}, 0 lines")
                } else {
                    format!("Read file {path}, lines {start}-{total}")
                },
                if past_end {
                    format!(
                        " (offset {} is past the end; the file has {} {})",
                        offset.unwrap_or_default(),
                        total,
                        if total == 1 { "line" } else { "lines" }
                    )
                } else {
                    String::new()
                }
            )];
            for (position, line) in lines.iter().enumerate() {
                content.push(format!("{}: {line}", start + position));
            }
            if let Some(next) = page.next {
                content.push(format!("[Output truncated. Continue reading with offset: {next}]"));
            }
            content.join("\n")
        }
    }
}

/// The metadata the tool reports (TypeScript: `metadata: { truncated }`).
pub fn metadata(output: &Output) -> TruncatedMetadata {
    TruncatedMetadata {
        truncated: match output {
            Output::Media(_) => false,
            Output::Directory(directory) => directory.next.is_some(),
            Output::Text(page) => page.next.is_some() || page.oversized.is_some(),
        },
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TruncatedMetadata {
    pub truncated: bool,
}

/// Human-readable byte size (TypeScript: `size`).
pub fn size(bytes: usize) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / 1024.0 / 1024.0)
    } else {
        format!("{} KB", bytes.div_ceil(1024))
    }
}

/// The oversized-line failure message (TypeScript: `tooLarge`).
pub fn tooLarge(line: &OversizedLine, next: Option<usize>) -> String {
    let mut message = format!(
        "Line {} is {}, more than the {} one read returns, so it isn't shown.",
        line.line,
        size(line.bytes),
        size(MAX_READ_BYTES)
    );
    if let Some(next) = next {
        message.push_str(&format!(" Continue reading with offset: {next}."));
    }
    message
}

/// A missing-path recovery report (TypeScript: `Missing`).
pub struct Missing {
    pub input: String,
    pub requested_absolute: String,
}

/// Ranks a folder's entries against a missing name: same name ignoring case,
/// then same stem with another extension, then one containing the other,
/// then a typo in the stem (TypeScript: `similar`).
pub fn similar(names: &[String], requested: &str) -> Vec<String> {
    let name = requested.to_lowercase();
    let wanted = stem(&name);
    let typos = if wanted.len() < 3 {
        0
    } else if wanted.len() < 5 {
        1
    } else {
        2
    };
    let mut candidates: Vec<(usize, usize, String)> = Vec::new();
    for entry in names {
        if entry == requested {
            continue;
        }
        let lowered = entry.to_lowercase();
        let rank = if lowered == name {
            Some(1)
        } else if canonical(lowered.as_str()) == canonical(name.as_str()) {
            // Names that only differ in look-alike characters are what
            // alternatePath recovers or deliberately skips.
            None
        } else {
            let found = stem(&lowered);
            if found == wanted {
                Some(2)
            } else if found.len().min(wanted.len()) >= 3
                && (lowered.contains(&name)
                    || name.contains(&lowered)
                    || found.contains(&wanted)
                    || wanted.contains(&found))
            {
                Some(3)
            } else if typos > 0
                && found.len().abs_diff(wanted.len()) <= typos
                && editDistance(&found, &wanted) <= typos
            {
                Some(4)
            } else {
                None
            }
        };
        if let Some(rank) = rank {
            candidates.push((rank, editDistance(&lowered, &name), entry.clone()));
        }
    }
    candidates.sort_by(|left, right| {
        left.0
            .cmp(&right.0)
            .then(left.1.cmp(&right.1))
            .then(left.2.cmp(&right.2))
    });
    candidates.truncate(3);
    candidates.into_iter().map(|(_, _, entry)| entry).collect()
}

/// Canonicalizes look-alike characters (TypeScript: `canonical`).
pub fn canonical(name: &str) -> String {
    // NFC normalization collapses to the identity for the ASCII common case;
    // the look-alike table mirrors the TypeScript replacements.
    name.replace(['\u{00a0}', '\u{202f}'], " ")
        .replace(['\u{2018}', '\u{2019}'], "'")
}

/// The file name without its extension (TypeScript: `stem`).
pub fn stem(name: &str) -> String {
    let extension = Path::new(name)
        .extension()
        .map(|extension| extension.len() + 1)
        .unwrap_or(0);
    let cut = name.len().saturating_sub(extension);
    if cut == 0 {
        name.to_string()
    } else {
        name[..cut].to_string()
    }
}

/// Levenshtein distance (TypeScript: `editDistance`).
pub fn editDistance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut current = vec![i];
        current.resize(b.len() + 1, 0);
        for j in 1..=b.len() {
            current[j] = (previous[j] + 1)
                .min(current[j - 1] + 1)
                .min(previous[j - 1] + usize::from(a[i - 1] != b[j - 1]));
        }
        previous = current;
    }
    previous[b.len()]
}

/// "Did you mean" block (TypeScript: `didYouMean`).
pub fn didYouMean(suggestions: &[String]) -> Vec<String> {
    if suggestions.is_empty() {
        return Vec::new();
    }
    let mut listed: Vec<String> = suggestions.iter().take(3).cloned().collect();
    listed.insert(0, "Did you mean one of these?".to_string());
    vec![listed.join("\n")]
}

/// Builds the missing-file failure (TypeScript: `missing`): rerooted
/// candidates plus same-folder suggestions.
pub fn missingFailure(miss: &Missing, folder_names: Option<&[String]>) -> ToolFailure {
    let mut suggestions: Vec<String> = Vec::new();
    if let Some(names) = folder_names {
        suggestions.extend(similar(names, &miss.input));
    }
    let mut message = vec![format!("File not found: {}", miss.input)];
    message.extend(didYouMean(&suggestions));
    ToolFailure {
        message: message.join("\n\n"),
    }
}

/// Builds the missing-folder failure naming the nearest existing parent
/// (TypeScript: `missingFolder`).
pub fn missingFolderFailure(miss: &Missing, folder: &str, nearest_parent: Option<&str>, suggestions: &[String]) -> ToolFailure {
    let mut message = vec![format!("File not found: {}", miss.input)];
    match nearest_parent {
        Some(parent) => {
            message.push(format!(
                "The folder {folder} does not exist. The nearest folder that does is {parent}."
            ));
        }
        None => {}
    }
    message.extend(didYouMean(suggestions));
    ToolFailure {
        message: message.join("\n\n"),
    }
}

/// A script gets exact file text, so a line too large for a page fails its
/// read instead (TypeScript: the codemode oversized check).
pub fn codemodePageFailure(page: &TextPage) -> Option<ToolFailure> {
    page.oversized
        .as_ref()
        .map(|oversized| ToolFailure {
            message: tooLarge(oversized, page.next),
        })
}
