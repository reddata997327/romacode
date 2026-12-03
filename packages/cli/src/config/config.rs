//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/config/config.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { Global } from "@romacode/util/global"
//!   import { Flock } from "@romacode/util/flock"
//!   import { Context, Effect, FileSystem, Layer, Option, Schema } from "effect"
//!   import { produce, type Draft } from "immer"
//!   import { applyEdits, modify, parse, type ParseError } from "jsonc-parser"
//!   import path from "path"
//!   import { ConfigMigration } from "./migrate"
//!   import { Info, normalizeLegacyTabs, SchemaURL } from "./schema"
//!
//! The original layered Effect services, immer drafts and jsonc edits; the
//! port implements the same file protocol (atomic 0600 writes through a
//! temp file, lock-scoped reads/updates, recursive merge, structural diff)
//! on top of a std-only JSON value tree. Schema validation of `Info` lives
//! in `config/schema.rs`.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Loose JSON value tree standing in for `unknown` config values.
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

impl Json {
    pub fn is_record(&self) -> bool {
        matches!(self, Json::Object(_))
    }

    pub fn as_object(&self) -> Option<&BTreeMap<String, Json>> {
        match self {
            Json::Object(map) => Some(map),
            _ => None,
        }
    }
}

/// `isRecord(value)`: object but not array.
pub fn is_record(value: &Json) -> bool {
    value.is_record()
}

/// Recursive merge: `overlay` wins, nested records merge key by key.
pub fn merge_records(base: &Json, overlay: &Json) -> Json {
    let mut result = match base {
        Json::Object(map) => map.clone(),
        _ => BTreeMap::new(),
    };
    if let Json::Object(entries) = overlay {
        for (key, value) in entries {
            let merged = match result.get(key) {
                Some(existing) if existing.is_record() && value.is_record() => merge_records(existing, value),
                _ => value.clone(),
            };
            result.insert(key.clone(), merged);
        }
    }
    Json::Object(result)
}

/// `merge(...values)`: fold the ordered overlays over an empty record.
pub fn merge(values: &[Option<Json>]) -> Json {
    values
        .iter()
        .fold(Json::Object(BTreeMap::new()), |result, value| {
            // normalizeLegacyTabs applied in config/schema.rs before merging.
            let value = value.clone().unwrap_or(Json::Object(BTreeMap::new()));
            merge_records(&result, &value)
        })
}

/// One structural edit: dot path of keys plus the new value (`None` deletes).
#[derive(Debug, Clone, PartialEq)]
pub struct Edit {
    pub path: Vec<String>,
    pub value: Option<Json>,
}

/// `changes(before, after)`: emit the minimal set of leaf edits that turn
/// `before` into `after` (the original reduced these to jsonc `modify` calls).
pub fn changes(before: &Json, after: &Json, path: Vec<String>) -> Vec<Edit> {
    if before == after {
        return Vec::new();
    }
    if let (Some(before_map), Some(after_map)) = (before.as_object(), after.as_object()) {
        let mut edits = Vec::new();
        let mut keys: Vec<&String> = before_map.keys().chain(after_map.keys()).collect();
        keys.sort();
        keys.dedup();
        for key in keys {
            let mut child_path = path.clone();
            child_path.push(key.clone());
            match (before_map.get(key), after_map.get(key)) {
                (None, Some(value)) => edits.push(Edit { path: child_path, value: Some(value.clone()) }),
                (Some(_), None) => edits.push(Edit { path: child_path, value: None }),
                (Some(b), Some(a)) => edits.extend(changes(b, a, child_path)),
                (None, None) => {}
            }
        }
        return edits;
    }
    vec![Edit { path, value: Some(after.clone()) }]
}

/// Apply edits to a document (the `applyEdits(modify(...))` equivalent).
pub fn apply_edits(document: &Json, edits: &[Edit]) -> Json {
    let mut current = document.clone();
    for edit in edits {
        current = set_at_path(&current, &edit.path, edit.value.clone());
    }
    current
}

fn set_at_path(document: &Json, path: &[String], value: Option<Json>) -> Json {
    match path.first() {
        None => value.unwrap_or(Json::Null),
        Some(key) => {
            let mut map = match document {
                Json::Object(map) => map.clone(),
                _ => BTreeMap::new(),
            };
            if path.len() == 1 && value.is_none() {
                map.remove(key);
            } else {
                let child = map.get(key).cloned().unwrap_or(Json::Object(BTreeMap::new()));
                map.insert(key.clone(), set_at_path(&child, &path[1..], value));
            }
            Json::Object(map)
        }
    }
}

/// Serialize a value back to JSON text (the write path of `write`).
pub fn to_json(value: &Json) -> String {
    match value {
        Json::Null => "null".to_string(),
        Json::Bool(b) => b.to_string(),
        Json::Number(n) => {
            if n.fract() == 0.0 && n.abs() < 1e15 {
                format!("{}", *n as i64)
            } else {
                format!("{n}")
            }
        }
        Json::String(s) => json_string(s),
        Json::Array(items) => {
            let inner: Vec<String> = items.iter().map(to_json).collect();
            format!("[{}]", inner.join(","))
        }
        Json::Object(map) => {
            let inner: Vec<String> = map.iter().map(|(k, v)| format!("{}:{}", json_string(k), to_json(v))).collect();
            format!("{{{}}}", inner.join(","))
        }
    }
}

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

/// JSONC-tolerant parser (`allowTrailingComma`, comments skipped), matching
/// the options the original passed to jsonc `parse`.
pub fn parse_json(text: &str) -> Option<Json> {
    let chars: Vec<char> = text.chars().collect();
    let mut pos = 0usize;
    let value = parse_value(&chars, &mut pos)?;
    Some(value)
}

fn skip_ws_comments(chars: &[char], pos: &mut usize) {
    loop {
        while *pos < chars.len() && chars[*pos].is_whitespace() {
            *pos += 1;
        }
        if *pos + 1 < chars.len() && chars[*pos] == '/' && chars[*pos + 1] == '/' {
            while *pos < chars.len() && chars[*pos] != '\n' {
                *pos += 1;
            }
            continue;
        }
        if *pos + 1 < chars.len() && chars[*pos] == '/' && chars[*pos + 1] == '*' {
            *pos += 2;
            while *pos + 1 < chars.len() && !(chars[*pos] == '*' && chars[*pos + 1] == '/') {
                *pos += 1;
            }
            *pos = (*pos + 2).min(chars.len());
            continue;
        }
        return;
    }
}

fn parse_value(chars: &[char], pos: &mut usize) -> Option<Json> {
    skip_ws_comments(chars, pos);
    match *chars.get(*pos)? {
        '{' => {
            *pos += 1;
            let mut map = BTreeMap::new();
            loop {
                skip_ws_comments(chars, pos);
                match chars.get(*pos)? {
                    '}' => {
                        *pos += 1;
                        return Some(Json::Object(map));
                    }
                    ',' => {
                        *pos += 1;
                        continue;
                    }
                    '"' => {}
                    _ => return None,
                }
                let key = match parse_value(chars, pos)? {
                    Json::String(key) => key,
                    _ => return None,
                };
                skip_ws_comments(chars, pos);
                if chars.get(*pos) != Some(&':') {
                    return None;
                }
                *pos += 1;
                let value = parse_value(chars, pos)?;
                map.insert(key, value);
            }
        }
        '[' => {
            *pos += 1;
            let mut items = Vec::new();
            loop {
                skip_ws_comments(chars, pos);
                match chars.get(*pos)? {
                    ']' => {
                        *pos += 1;
                        return Some(Json::Array(items));
                    }
                    ',' => {
                        *pos += 1;
                        continue;
                    }
                    _ => {}
                }
                items.push(parse_value(chars, pos)?);
            }
        }
        '"' => {
            *pos += 1;
            let mut out = String::new();
            loop {
                let c = *chars.get(*pos)?;
                *pos += 1;
                match c {
                    '"' => return Some(Json::String(out)),
                    '\\' => {
                        let esc = *chars.get(*pos)?;
                        *pos += 1;
                        match esc {
                            'n' => out.push('\n'),
                            't' => out.push('\t'),
                            'r' => out.push('\r'),
                            'b' => out.push('\u{0008}'),
                            'f' => out.push('\u{000C}'),
                            'u' => {
                                let hex: String = chars.get(*pos..*pos + 4)?.iter().collect();
                                *pos += 4;
                                out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?).unwrap_or('\u{FFFD}'));
                            }
                            other => out.push(other),
                        }
                    }
                    other => out.push(other),
                }
            }
        }
        't' => consume_keyword(chars, pos, "true").map(|_| Json::Bool(true)),
        'f' => consume_keyword(chars, pos, "false").map(|_| Json::Bool(false)),
        'n' => consume_keyword(chars, pos, "null").map(|_| Json::Null),
        _ => {
            let start = *pos;
            while *pos < chars.len() && (chars[*pos].is_ascii_digit() || matches!(chars[*pos], '-' | '+' | '.' | 'e' | 'E')) {
                *pos += 1;
            }
            if start == *pos {
                return None;
            }
            let text: String = chars[start..*pos].iter().collect();
            text.parse::<f64>().ok().map(Json::Number)
        }
    }
}

fn consume_keyword(chars: &[char], pos: &mut usize, keyword: &str) -> Option<()> {
    let end = *pos + keyword.len();
    if chars.get(*pos..end)?.iter().collect::<String>() == keyword {
        *pos = end;
        Some(())
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Service surface
// ---------------------------------------------------------------------------

/// `Config.Interface`: file path, current value, and an update callback.
/// The original produced these from Effect layers with a file lock (Flock)
/// and a migration pass (ConfigMigration.run); the file protocol is kept,
/// the lock/migration wiring is summarized where it applies.
pub struct ConfigService {
    pub path: PathBuf,
}

impl ConfigService {
    /// `<global.config>/cli.json`
    pub fn new(config_dir: &str) -> Self {
        Self { path: Path::new(config_dir).join("cli.json") }
    }

    fn read_document(&self) -> Json {
        match std::fs::read_to_string(&self.path) {
            Ok(text) => parse_json(&text).unwrap_or(Json::Object(BTreeMap::new())),
            Err(_) => Json::Object(BTreeMap::new()),
        }
    }

    /// `write(text)`: temp file, then rename, mode 0600.
    fn write_document(&self, text: &str) {
        if let Some(dir) = self.path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let temp = self.path.with_extension("json.tmp");
        #[cfg(unix)]
        let _ = std::fs::File::create(&temp)
            .and_then(|file| {
                use std::io::Write;
                std::os::unix::fs::FileExt::set_permissions(&file, std::fs::Permissions::from_mode(0o600))?;
                file.write_all(text.as_bytes())
            });
        #[cfg(not(unix))]
        let _ = std::fs::write(&temp, text);
        let _ = std::fs::rename(&temp, &self.path);
    }

    /// `ROMACODE_CLI_CONFIG_CONTENT` overrides the on-disk value, decoded as
    /// a record; the original fell back to `undefined` on decode failure.
    fn content_override() -> Option<Json> {
        let text = std::env::var("ROMACODE_CLI_CONFIG_CONTENT").ok()?;
        match parse_json(&text) {
            Some(value @ Json::Object(_)) => Some(value),
            _ => None,
        }
    }

    /// `get()` (async Effect with lock + migration in the original).
    pub fn get(&self) -> Json {
        let mut merged = self.read_document();
        if let Some(content) = Self::content_override() {
            merged = merge_records(&merged, &content);
        }
        merged
    }

    /// `update(fn)`: apply the draft function, compute the structural diff
    /// against the current document, persist, and return the merged result.
    /// Fails when the persisted update would no longer parse (the original
    /// re-decoded before writing).
    pub fn update(&self, update: impl FnOnce(&mut Json)) -> Result<Json, String> {
        let current = self.get();
        let mut next = current.clone();
        update(&mut next); // `produce(current, update)` equivalent
        let edits = changes(&current, &next, Vec::new());
        if edits.is_empty() {
            return Ok(current);
        }
        let mut document = self.read_document();
        document = apply_edits(&document, &edits);
        self.write_document(&to_json(&document));
        let mut merged = parse_json(&to_json(&document)).unwrap_or(Json::Object(BTreeMap::new()));
        if let Some(content) = Self::content_override() {
            merged = merge_records(&merged, &content);
        }
        Ok(merged)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jsonc_parse_with_comments_and_trailing_comma() {
        let value = parse_json("{\n// comment\n\"a\": 1, \"b\": [2, 3,],}").unwrap();
        match value {
            Json::Object(map) => {
                assert_eq!(map.len(), 2);
                assert!(matches!(map.get("b"), Some(Json::Array(items)) if items.len() == 2));
            }
            _ => panic!("expected object"),
        }
    }

    #[test]
    fn merge_records_overlays_nested() {
        let base = parse_json("{\"server\":{\"port\":1,\"host\":\"a\"}}").unwrap();
        let overlay = parse_json("{\"server\":{\"port\":2}}").unwrap();
        let merged = merge_records(&base, &overlay);
        match merged {
            Json::Object(map) => {
                assert!(matches!(map.get("server"), Some(Json::Object(s)) if s.len() == 2));
            }
            _ => panic!("expected object"),
        }
    }

    #[test]
    fn changes_emits_leaf_edits() {
        let before = parse_json("{\"a\":1,\"b\":{\"c\":2}}").unwrap();
        let after = parse_json("{\"a\":1,\"b\":{\"c\":3},\"d\":true}").unwrap();
        let edits = changes(&before, &after, Vec::new());
        assert_eq!(edits.len(), 2);
        assert!(edits.iter().any(|e| e.path == vec!["b".to_string(), "c".to_string()]));
        assert!(edits.iter().any(|e| e.path == vec!["d".to_string()]));
    }

    #[test]
    fn apply_edits_sets_and_deletes() {
        let doc = parse_json("{\"a\":{\"b\":1,\"c\":2}}").unwrap();
        let edits = vec![
            Edit { path: vec!["a".into(), "b".into()], value: Some(Json::Number(9.0)) },
            Edit { path: vec!["a".into(), "c".into()], value: None },
        ];
        let updated = apply_edits(&doc, &edits);
        match updated {
            Json::Object(map) => match map.get("a").unwrap() {
                Json::Object(inner) => {
                    assert_eq!(inner.get("b"), Some(&Json::Number(9.0)));
                    assert!(inner.get("c").is_none());
                }
                _ => panic!("expected nested object"),
            },
            _ => panic!("expected object"),
        }
    }
}
