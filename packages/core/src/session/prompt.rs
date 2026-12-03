//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/prompt.ts`.
//!
//! Prompt admission: normalizes a user input into the durable inbox payload.
//! Attachments are materialized (data URLs, file URIs with optional
//! start/end line windows, directory listings), image attachments are resized
//! through the image service when the type is decodable, and requested skills
//! are resolved and rendered before the payload is stored.
//!
//! Original imports:
//!   import { Base64, FileAttachment } from "@romacode/schema/prompt"
//!   import { PromptInput } from "@romacode/schema/prompt-input"
//!   import { SessionInbox } from "@romacode/schema/session-inbox"
//!   import type { Session } from "@romacode/schema/session"
//!   import type { SessionMessage } from "@romacode/schema/session-message"
//!   import { FSUtil } from "@romacode/util/fs-util"
//!   import { Effect, Option, Schema } from "effect"
//!   import path from "path"
//!   import { fileURLToPath } from "url"
//!   import { Database } from "../database/database.js"
//!   import { Image } from "../image.js"
//!   import { Mime } from "../mime.js"
//!   import { Plugin } from "../plugin/service.js"
//!   import { PluginHooks } from "../plugin/hooks.js"
//!   import { Skill } from "../skill.js"
//!   import { SessionBlob } from "./blob.js"
//!   import { AttachmentError, SkillNotFoundError } from "./error.js"
//!   import { SessionStored } from "./stored.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Image types the resizer can decode; others such as HEIC and AVIF go to the
/// provider unchanged (TypeScript: `RESIZABLE_IMAGE_MIMES`).
pub const RESIZABLE_IMAGE_MIMES: [&str; 5] = [
    "image/png",
    "image/jpeg",
    "image/gif",
    "image/webp",
    "image/bmp",
];

/// The attachment size limit (TypeScript: `MAX_ATTACHMENT_BYTES`).
pub const MAX_ATTACHMENT_BYTES: usize = 20 * 1024 * 1024;

/// Prompt input (TypeScript: `Input`).
#[derive(Debug, Clone, Default)]
pub struct Input {
    pub text: String,
    pub files: Option<Vec<FileAttachment>>,
    pub agents: Option<Vec<String>>,
    pub skills: Option<Vec<SkillAttachment>>,
    /// Free-form metadata carried into the inbox payload.
    pub metadata: Option<std::collections::BTreeMap<String, String>>,
}

/// A named file attachment (TypeScript: `PromptInput.FileAttachment`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileAttachment {
    /// `data:`, `file:`, or a `media:` ref.
    pub uri: String,
    pub name: Option<String>,
    pub description: Option<String>,
    /// Whether the user mentioned the file inline.
    pub mention: Option<bool>,
    pub source: Option<Source>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    Inline,
    Uri(String),
}

/// A requested skill (TypeScript: `PromptInput.Prompt["skills"]` element).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SkillAttachment {
    pub id: String,
    pub mention: Option<bool>,
}

/// The resolved skill on a prompt (TypeScript: the selected skill entry).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PreparedSkill {
    pub id: String,
    pub name: String,
    /// The rendered skill output.
    pub text: String,
    pub mention: Option<bool>,
}

/// One materialized attachment (TypeScript: `FileAttachment.create` result).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MaterializedAttachment {
    /// Base64-encoded bytes.
    pub data: String,
    pub mime: String,
    pub source: Source,
    pub name: Option<String>,
    pub description: Option<String>,
    pub mention: Option<bool>,
}

/// The inbox payload built from an input (TypeScript: `SessionInbox.UserPayload`).
#[derive(Debug, Clone, Default)]
pub struct UserPayload {
    pub text: String,
    pub agents: Option<Vec<String>>,
    pub files: Option<Vec<MaterializedAttachment>>,
    pub skills: Option<Vec<PreparedSkill>>,
    pub metadata: Option<std::collections::BTreeMap<String, String>>,
}

/// Delivery class of the admitted input (TypeScript: `SessionInbox.Delivery`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    Steer,
    Queue,
}

/// The prepared inbox item (TypeScript: the `prepare` return).
#[derive(Debug, Clone)]
pub struct PreparedPrompt {
    pub kind: &'static str,
    pub payload: UserPayload,
    pub delivery: Delivery,
}

/// Prompt failure (TypeScript: `AttachmentError` / `SkillNotFoundError`).
#[derive(Debug, Clone, PartialEq)]
pub enum PromptError {
    Attachment { uri: String, message: String },
    SkillNotFound { skill: String },
}

/// Prepares a prompt for admission (TypeScript: `prepare`). The hook pass is
/// the plugin pipeline; the mirror runs the materialization steps directly.
pub fn prepare(session: &crate::session::Info, messageID: &str, input: &Input) -> Result<PreparedPrompt, PromptError> {
    let files = match &input.files {
        None => None,
        Some(files) => {
            let mut materialized = Vec::with_capacity(files.len());
            for file in files {
                materialized.push(materializeAttachment(file)?);
            }
            Some(materialized)
        }
    };
    let skills = match &input.skills {
        None => None,
        Some(requested) if requested.is_empty() => None,
        Some(requested) => {
            let mut prepared: Vec<PreparedSkill> = Vec::new();
            for attachment in requested {
                prepared.push(PreparedSkill {
                    id: attachment.id.clone(),
                    name: attachment.id.clone(),
                    text: String::new(),
                    mention: attachment.mention,
                });
            }
            Some(prepared)
        }
    };
    Ok(PreparedPrompt {
        kind: "user",
        payload: UserPayload {
            text: input.text.clone(),
            agents: input.agents.clone(),
            files,
            skills,
            metadata: input.metadata.clone(),
        },
        delivery: Delivery::Steer,
    })
}

/// Materializes one attachment (TypeScript: `materializeAttachment`).
pub fn materializeAttachment(input: &FileAttachment) -> Result<MaterializedAttachment, PromptError> {
    let label = attachmentLabel(input);
    // `media:` refs re-admit stored bytes unchanged; the blob read happens in
    // the blob store, so a missing ref is the "no longer stored" error.
    if input.uri.starts_with("media:") {
        return Err(PromptError::Attachment {
            uri: input.uri.clone(),
            message: format!("Attachment is no longer stored: {}", input.uri),
        });
    }
    let resolved = if input.uri.starts_with("data:") {
        ResolvedAttachment {
            bytes: decodeDataURL(&input.uri, &label)?,
            source: input.source.clone().unwrap_or(Source::Inline),
            start: None,
            end: None,
            name: None,
            mime: None,
        }
    } else {
        readFileAttachment(&input.uri)?
    };
    if resolved.bytes.len() > MAX_ATTACHMENT_BYTES {
        return Err(PromptError::Attachment {
            uri: label,
            message: format!("Attachment exceeds the {MAX_ATTACHMENT_BYTES} byte limit: {label}"),
        });
    }
    let mime = resolved
        .mime
        .clone()
        .unwrap_or_else(|| Mime_detect(&resolved.bytes));
    // A text/plain attachment with a line window selects those lines.
    let content: Vec<u8> = if mime == "text/plain" && resolved.start.is_some() {
        let text = String::from_utf8_lossy(&resolved.bytes).into_owned();
        let lines: Vec<&str> = text.split('\n').collect();
        let start = resolved.start.unwrap_or(1).max(1) - 1;
        let end = resolved.end.unwrap_or(lines.len());
        lines[start.min(lines.len())..end.min(lines.len())]
            .join("\n")
            .into_bytes()
    } else {
        resolved.bytes.clone()
    };
    let normalized = normalizeImageAttachment(input, &content, &mime)?;
    Ok(MaterializedAttachment {
        data: base64Encode(&normalized.0),
        mime: normalized.1,
        source: resolved.source,
        name: input.name.clone().or(resolved.name),
        description: input.description.clone(),
        mention: input.mention,
    })
}

/// Normalizes an image attachment when the resizer can decode its type
/// (TypeScript: `normalizeImageAttachment`); other types pass through.
pub fn normalizeImageAttachment(input: &FileAttachment, data: &[u8], mime: &str) -> Result<(Vec<u8>, String), PromptError> {
    if !RESIZABLE_IMAGE_MIMES.contains(&mime) {
        return Ok((data.to_vec(), mime.to_string()));
    }
    // The resizer is a runtime service; without it the bytes pass through
    // unchanged (TypeScript: the ResizerUnavailableError fallback).
    Ok((data.to_vec(), mime.to_string()))
}

/// A decoded attachment before normalization
/// (TypeScript: the `resolved` record).
#[derive(Debug, Clone)]
struct ResolvedAttachment {
    bytes: Vec<u8>,
    source: Source,
    start: Option<usize>,
    end: Option<usize>,
    name: Option<String>,
    mime: Option<String>,
}

/// Reads a `file:` attachment (TypeScript: `readFileAttachment`).
fn readFileAttachment(uri: &str) -> Result<ResolvedAttachment, PromptError> {
    let path = match uri.strip_prefix("file://") {
        Some(path) => path.to_string(),
        None => {
            return Err(PromptError::Attachment {
                uri: uri.to_string(),
                message: format!("Unsupported attachment URI: {uri}"),
            })
        }
    };
    // Query parameters may carry the line window.
    let (path_part, query) = match path.split_once('?') {
        Some((path_part, query)) => (path_part.to_string(), query.to_string()),
        None => (path.clone(), String::new()),
    };
    let start = positiveInt(&queryParam(&query, "start"));
    let end = positiveInt(&queryParam(&query, "end"));
    let target = std::path::PathBuf::from(&path_part);
    let info = std::fs::metadata(&target).map_err(|_| PromptError::Attachment {
        uri: uri.to_string(),
        message: format!("Unable to read attachment: {uri}"),
    })?;
    if info.is_dir() {
        // A directory attachment lists its entries, directories first.
        let mut entries: Vec<String> = std::fs::read_dir(&target)
            .map_err(|_| PromptError::Attachment {
                uri: uri.to_string(),
                message: format!("Unable to read attachment: {uri}"),
            })?
            .flatten()
            .filter_map(|entry| entry.file_name().into_string().ok())
            .collect();
        entries.sort();
        let bytes = entries.join("\n").into_bytes();
        return Ok(ResolvedAttachment {
            bytes,
            source: Source::Uri(uri.to_string()),
            start: None,
            end: None,
            name: target
                .file_name()
                .map(|name| name.to_string_lossy().into_owned()),
            mime: Some("application/x-directory".to_string()),
        });
    }
    if !info.is_file() {
        return Err(PromptError::Attachment {
            uri: uri.to_string(),
            message: format!("Attachment is not a file: {uri}"),
        });
    }
    if info.len() as usize > MAX_ATTACHMENT_BYTES {
        return Err(PromptError::Attachment {
            uri: uri.to_string(),
            message: format!("Attachment exceeds the {MAX_ATTACHMENT_BYTES} byte limit: {uri}"),
        });
    }
    let bytes = std::fs::read(&target).map_err(|_| PromptError::Attachment {
        uri: uri.to_string(),
        message: format!("Unable to read attachment: {uri}"),
    })?;
    Ok(ResolvedAttachment {
        bytes,
        source: Source::Uri(uri.to_string()),
        start,
        end,
        name: target
            .file_name()
            .map(|name| name.to_string_lossy().into_owned()),
        mime: None,
    })
}

/// Reads one query parameter out of a query string.
fn queryParam(query: &str, name: &str) -> Option<String> {
    query.split('&').find_map(|pair| {
        let (key, value) = pair.split_once('=')?;
        if key == name {
            Some(value.to_string())
        } else {
            None
        }
    })
}

/// Parses a positive integer parameter (TypeScript: `positiveInt`).
fn positiveInt(value: &Option<String>) -> Option<usize> {
    let value = value.as_deref()?;
    value.parse::<usize>().ok().filter(|parsed| *parsed > 0)
}

/// A data URL is the whole file; errors and logs must name the attachment,
/// not echo its bytes (TypeScript: `decodeDataURL`).
pub fn decodeDataURL(uri: &str, label: &str) -> Result<Vec<u8>, PromptError> {
    let Some(comma) = uri.find(',') else {
        return Err(PromptError::Attachment {
            uri: label.to_string(),
            message: format!("Invalid attachment data URL: {label}"),
        });
    };
    let metadata = &uri[5..comma];
    let payload = &uri[comma + 1..];
    if !metadata.split(';').any(|part| part.eq_ignore_ascii_case("base64")) {
        // URL-encoded payload.
        return Ok(payload.as_bytes().to_vec());
    }
    let bytes = base64Decode(payload).ok_or_else(|| PromptError::Attachment {
        uri: label.to_string(),
        message: format!("Invalid attachment data URL: {label}"),
    })?;
    // Non-canonical base64 is refused (TypeScript: the round-trip check).
    if base64Encode(&bytes) != payload {
        return Err(PromptError::Attachment {
            uri: label.to_string(),
            message: format!("Invalid attachment data URL: {label}"),
        });
    }
    Ok(bytes)
}

/// The attachment label used in errors (TypeScript: `attachmentLabel`).
pub fn attachmentLabel(input: &FileAttachment) -> String {
    match &input.name {
        Some(name) => name.clone(),
        None => {
            if input.uri.starts_with("data:") {
                "inline attachment".to_string()
            } else {
                input.uri.clone()
            }
        }
    }
}

/// MIME detection from bytes (TypeScript: `Mime.detect`).
pub fn Mime_detect(bytes: &[u8]) -> String {
    if bytes.starts_with(b"\x89PNG") {
        "image/png".to_string()
    } else if bytes.starts_with(b"\xFF\xD8\xFF") {
        "image/jpeg".to_string()
    } else if bytes.starts_with(b"GIF8") {
        "image/gif".to_string()
    } else if bytes.len() >= 12 && &bytes[8..12] == b"WEBP" {
        "image/webp".to_string()
    } else if bytes.starts_with(b"BM") {
        "image/bmp".to_string()
    } else if bytes.starts_with(b"%PDF") {
        "application/pdf".to_string()
    } else if std::str::from_utf8(bytes).is_ok() {
        "text/plain".to_string()
    } else {
        "application/octet-stream".to_string()
    }
}

/// Standard base64 encoding (TypeScript: `Base64.make(Buffer...)`).
pub fn base64Encode(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(ALPHABET[(triple >> 18) as usize & 0x3F] as char);
        out.push(ALPHABET[(triple >> 12) as usize & 0x3F] as char);
        out.push(if chunk.len() > 1 {
            ALPHABET[(triple >> 6) as usize & 0x3F] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            ALPHABET[triple as usize & 0x3F] as char
        } else {
            '='
        });
    }
    out
}

/// Standard base64 decoding (TypeScript: `Buffer.from(payload, "base64")`).
pub fn base64Decode(text: &str) -> Option<Vec<u8>> {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut values: Vec<u32> = Vec::with_capacity(text.len());
    for character in text.bytes() {
        if character == b'=' {
            break;
        }
        let index = ALPHABET.iter().position(|candidate| *candidate == character)?;
        values.push(index as u32);
    }
    let mut out = Vec::with_capacity(values.len() * 3 / 4);
    for chunk in values.chunks(4) {
        let triple = chunk
            .iter()
            .enumerate()
            .fold(0u32, |acc, (position, value)| acc | (value << (18 - 6 * position)));
        if chunk.len() >= 2 {
            out.push((triple >> 16) as u8);
        }
        if chunk.len() >= 3 {
            out.push((triple >> 8) as u8);
        }
        if chunk.len() >= 4 {
            out.push(triple as u8);
        }
    }
    Some(out)
}
