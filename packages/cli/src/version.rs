//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/version.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { Option, Schema } from "effect"
//!
//! The TypeScript build injects ROMACODE_VERSION / ROMACODE_CHANNEL /
//! ROMACODE_ARTIFACT / ROMACODE_RELEASE_HIGHLIGHTS as globals. The Rust build
//! surface reads them from the process environment (`option_env!` provides the
//! compile-time equivalent without external crates), falling back to the same
//! defaults as the original.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::sync::OnceLock;

/// Compile-time version, injected by the build (default `"local"`).
pub const ROMACODE_VERSION: &str = match option_env!("ROMACODE_VERSION") {
    Some(v) => v,
    None => "local",
};

/// Compile-time release channel, injected by the build (default `"local"`).
pub const ROMACODE_CHANNEL: &str = match option_env!("ROMACODE_CHANNEL") {
    Some(v) => v,
    None => "local",
};

/// Compile-time artifact flavor, injected by the build (default `"cli"`).
pub const ROMACODE_ARTIFACT: &str = match option_env!("ROMACODE_ARTIFACT") {
    Some(v) => v,
    None => "cli",
};

/// One highlight from the release notes: `{"title": string, "body": string}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Highlight {
    pub title: String,
    pub body: String,
}

/// `ROMACODE_LOCAL` in the original: the channel is the development default.
pub const ROMACODE_LOCAL: bool = const_str_eq(ROMACODE_CHANNEL, "local");

/// Const string equality (str `==` is not a const fn).
const fn const_str_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// Stable release builds embed the release notes' Highlights; every other
/// build has none. The original decodes the embedded JSON
/// `Array({title, body})` via Effect Schema and falls back to `[]` on any
/// decode failure; this port parses the same JSON with a std-only scanner and
/// also falls back to an empty list.
pub fn ROMACODE_HIGHLIGHTS() -> &'static [Highlight] {
    static HIGHLIGHTS: OnceLock<Vec<Highlight>> = OnceLock::new();
    HIGHLIGHTS.get_or_init(|| {
        let raw = match option_env!("ROMACODE_RELEASE_HIGHLIGHTS") {
            Some(raw) => raw,
            None => return Vec::new(),
        };
        parse_highlights(raw).unwrap_or_default()
    })
}

/// Extracts `{ "title": string, "body": string }` entries from a JSON array.
fn parse_highlights(text: &str) -> Option<Vec<Highlight>> {
    let bytes = text.as_bytes();
    let mut i = skip_ws(bytes, 0)?;
    if bytes.get(i) != Some(&b'[') {
        return None;
    }
    i = skip_ws(bytes, i + 1)?;
    let mut out = Vec::new();
    if bytes.get(i) == Some(&b']') {
        return Some(out);
    }
    loop {
        let (title, next) = parse_string_field(bytes, i, "title")?;
        let (body, next) = parse_string_field(bytes, next, "body")?;
        out.push(Highlight { title, body });
        let next = skip_ws(bytes, next)?;
        match bytes.get(next) {
            Some(&b',') => i = skip_ws(bytes, next + 1)?,
            Some(&b']') => return Some(out),
            _ => return None,
        }
    }
}

/// Parses `"key":"value"` starting at `i` (which may sit on the key or any
/// preceding fields of the same object); returns the value and the offset just
/// after it.
fn parse_string_field(bytes: &[u8], start: usize, key: &str) -> Option<(String, usize)> {
    let mut i = start;
    // Scan forward for the quoted key, tolerating sibling fields and whitespace.
    let needle = format!("\"{}\"", key);
    let hay = std::str::from_utf8(bytes).ok()?;
    let rel = hay[i..].find(&needle)? + i;
    i = skip_ws(bytes, rel + needle.len())?;
    if bytes.get(i) != Some(&b':') {
        return None;
    }
    i = skip_ws(bytes, i + 1)?;
    let (value, next) = parse_json_string(bytes, i)?;
    Some((value, next))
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
                        let code = u32::from_str_radix(hex, 16).ok()?;
                        out.push(char::from_u32(code).unwrap_or('\u{FFFD}'));
                        i += 4;
                    }
                    _ => return None,
                }
                i += 1;
            }
            _ => {
                // Copy the whole UTF-8 sequence, not just one byte.
                let chunk = std::str::from_utf8(&bytes[i..i + utf8_len(bytes[i])]).ok()?;
                out.push_str(chunk);
                i += utf8_len(bytes[i]);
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

fn skip_ws(bytes: &[u8], mut i: usize) -> Option<usize> {
    while i < bytes.len() && matches!(bytes[i], b' ' | b'\t' | b'\n' | b'\r') {
        i += 1;
    }
    if i >= bytes.len() {
        None
    } else {
        Some(i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlights_parser_handles_nested_strings() {
        let parsed = parse_highlights(r#"[{"title":"a \"b\"","body":"line\ntwo"},{"title":"c","body":"d"}]"#);
        assert_eq!(parsed.as_ref().unwrap().len(), 2);
        assert_eq!(parsed.as_ref().unwrap()[0].title, "a \"b\"");
        assert_eq!(parsed.as_ref().unwrap()[1].body, "d");
    }

    #[test]
    fn highlights_parser_rejects_garbage() {
        assert!(parse_highlights("not json").is_none());
        assert!(parse_highlights("[]").unwrap().is_empty());
    }
}
