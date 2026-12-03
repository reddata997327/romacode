//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/app-archive.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { Schema } from "effect"
//!
//! The web UI the CLI serves, embedded as one binary file: a little-endian
//! u32 byte length of a JSON index, the index of each asset's
//! `[offset, length]` in the body, then the body of brotli-compressed assets.
//! Raw bytes keep the archive the size of its compressed assets; a JavaScript
//! string would add base64's third, and Bun's bytecode stores it twice.
//!
//! The original decoded the index JSON through an Effect Schema; this port
//! uses a small std-only parser for the same `Record<string, [number,
//! number]>` shape.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Builds the archive: `[u32 LE index length][index JSON][asset bytes...]`.
pub fn encode(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut index = String::from("{");
    let mut at: u32 = 0;
    for (position, (key, body)) in entries.iter().enumerate() {
        if position > 0 {
            index.push(',');
        }
        index.push_str(&json_string(key));
        index.push_str(&format!("[{},{}]", at, body.len()));
        at += body.len() as u32;
    }
    index.push('}');
    let index_bytes = index.as_bytes();
    let mut out = Vec::with_capacity(4 + index_bytes.len() + entries.iter().map(|e| e.1.len()).sum::<usize>());
    out.extend_from_slice(&(index_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(index_bytes);
    for (_key, body) in entries {
        out.extend_from_slice(body);
    }
    out
}

/// A parsed index entry: the asset key and its `[offset, length]` window
/// inside the archive body (after the 4-byte header and index JSON).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetRange {
    pub key: String,
    pub offset: usize,
    pub length: usize,
}

impl AssetRange {
    /// The compressed bytes of this asset, as a view into the archive.
    pub fn slice<'a>(&self, archive: &'a [u8]) -> &'a [u8] {
        let start = self.body_start(archive) + self.offset;
        &archive[start..start + self.length]
    }

    /// Byte offset at which the asset body begins in the archive.
    fn body_start(&self, archive: &[u8]) -> usize {
        4 + index_length(archive)
    }
}

/// Each asset's compressed bytes as `[offset, length]` windows, in index
/// order. Zero-copy equivalent of the original's `Record<string, Uint8Array>`
/// of `subarray` views.
pub fn decode(archive: &[u8]) -> Vec<AssetRange> {
    let index_len = index_length(archive);
    let body = 4 + index_len;
    let text = std::str::from_utf8(&archive[4..body]).unwrap_or("");
    parse_index(text)
        .into_iter()
        .map(|(key, (offset, size))| AssetRange { key, offset, length: size })
        .collect()
}

/// Owned convenience: copies each asset out of the archive.
pub fn decode_owned(archive: &[u8]) -> std::collections::HashMap<String, Vec<u8>> {
    let body_start = 4 + index_length(archive);
    decode(archive)
        .into_iter()
        .map(|entry| {
            let start = body_start + entry.offset;
            (entry.key, archive[start..start + entry.length].to_vec())
        })
        .collect()
}

fn index_length(archive: &[u8]) -> usize {
    if archive.len() < 4 {
        return 0;
    }
    u32::from_le_bytes([archive[0], archive[1], archive[2], archive[3]]) as usize
}

/// Parses `{"key":[offset,length],...}` into insertion-ordered pairs.
fn parse_index(text: &str) -> Vec<(String, (u32, u32))> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = match bytes.first() {
        Some(&b'{') => 1,
        _ => return out,
    };
    loop {
        while i < bytes.len() && matches!(bytes[i], b' ' | b'\t' | b'\n' | b'\r' | b',') {
            i += 1;
        }
        if i >= bytes.len() {
            return out;
        }
        if bytes[i] == b'}' {
            return out;
        }
        // Key
        if bytes[i] != b'"' {
            return out;
        }
        let (key, next) = match parse_json_string(bytes, i) {
            Some(pair) => pair,
            None => return out,
        };
        i = next;
        while i < bytes.len() && matches!(bytes[i], b' ' | b'\t' | b'\n' | b'\r' | b':') {
            i += 1;
        }
        // [offset, length]
        let (offset, next) = match parse_json_number(bytes, i) {
            Some(pair) => pair,
            None => return out,
        };
        i = next;
        while i < bytes.len() && matches!(bytes[i], b' ' | b'\t' | b'\n' | b'\r' | b',') {
            i += 1;
        }
        let (length, next) = match parse_json_number(bytes, i) {
            Some(pair) => pair,
            None => return out,
        };
        i = next;
        out.push((key, (offset, length)));
    }
}

fn parse_json_number(bytes: &[u8], start: usize) -> Option<(u32, usize)> {
    let mut i = start;
    while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'-') {
        i += 1;
    }
    if i == start {
        return None;
    }
    let text = std::str::from_utf8(&bytes[start..i]).ok()?;
    text.parse::<u32>().ok().map(|value| (value, i))
}

fn parse_json_string(bytes: &[u8], start: usize) -> Option<(String, usize)> {
    if bytes.get(start) != Some(&b'"') {
        return None;
    }
    let mut out = String::new();
    let mut i = start + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => return Some((out, i + 1)),
            b'\\' => {
                i += 1;
                let escaped = *bytes.get(i)?;
                match escaped {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000C}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let hex = std::str::from_utf8(bytes.get(i + 1..i + 5)?).ok()?;
                        out.push(char::from_u32(u32::from_str_radix(hex, 16).ok()?).unwrap_or('\u{FFFD}'));
                        i += 4;
                    }
                    _ => return None,
                }
                i += 1;
            }
            _ => {
                let len = utf8_len(bytes[i]);
                out.push_str(std::str::from_utf8(&bytes[i..i + len]).ok()?);
                i += len;
            }
        }
    }
    None
}

fn utf8_len(first: u8) -> usize {
    if first < 0x80 {
        1
    } else if first >> 5 == 0b110 {
        2
    } else if first >> 4 == 0b1110 {
        3
    } else {
        4
    }
}

/// Minimal JSON string encoder (quotes + the two mandatory escapes plus
/// control characters), matching `JSON.stringify` for asset keys.
pub fn json_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_entries() {
        let archive = encode(&[("a.js", b"AAAA"), ("b.css", b"BB")]);
        let ranges = decode(&archive);
        assert_eq!(ranges.len(), 2);
        assert_eq!(ranges[0].key, "a.js");
        assert_eq!(ranges[0].slice(&archive), b"AAAA");
        assert_eq!(ranges[1].slice(&archive), b"BB");
    }

    #[test]
    fn owned_decode_matches() {
        let archive = encode(&[("x", &[1u8, 2, 3])]);
        let owned = decode_owned(&archive);
        assert_eq!(owned.get("x").unwrap(), &vec![1u8, 2, 3]);
    }
}
