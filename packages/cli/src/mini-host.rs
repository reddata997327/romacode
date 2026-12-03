//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/mini-host.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import type { MiniFrontendInput } from "@romacode/tui/mini"
//!   import { createModelPreferenceRepository } from "@romacode/tui/model-preference"
//!   import fs from "node:fs"
//!   import { readFile } from "node:fs/promises"
//!   import path from "node:path"
//!   import { ReadStream } from "node:tty"
//!   import { ROMACODE_VERSION } from "./version"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const INTERACTIVE_INPUT_ERROR: &str = "romacode mini requires a controlling terminal for input";

/// A terminal source for interactive input: the inherited stdio stdin when it
/// is a TTY, otherwise a freshly opened handle to the controlling terminal.
pub enum StdinSource {
    Inherited,
    Terminal(std::fs::File),
}

/// `InteractiveStdin` in the original: the input stream plus a `cleanup()`
/// that destroys the opened terminal handle exactly once.
pub struct InteractiveStdin {
    pub stdin: StdinSource,
    cleaned: bool,
}

impl InteractiveStdin {
    pub fn cleanup(&mut self) {
        if self.cleaned {
            return;
        }
        self.cleaned = true;
        // Dropping the File closes the /dev/tty or CONIN$ handle, the Rust
        // equivalent of ReadStream.destroy().
    }
}

/// `resolveInteractiveStdin`: use the inherited stdin when it is a TTY;
/// otherwise open the platform's controlling terminal (`CONIN$` on Windows,
/// `/dev/tty` elsewhere). Failure becomes `INTERACTIVE_INPUT_ERROR`.
pub fn resolve_interactive_stdin(stdin_is_tty: bool) -> Result<InteractiveStdin, String> {
    if stdin_is_tty {
        return Ok(InteractiveStdin { stdin: StdinSource::Inherited, cleaned: false });
    }
    let target = if cfg!(windows) { "CONIN$" } else { "/dev/tty" };
    match std::fs::File::open(target) {
        Ok(file) => Ok(InteractiveStdin { stdin: StdinSource::Terminal(file), cleaned: false }),
        Err(cause) => Err(format!("{INTERACTIVE_INPUT_ERROR} ({cause})")),
    }
}

/// `usingInteractiveStdin`: run `body` with the resolved terminal and always
/// clean up afterwards. Async/promise-based in the original; plain
/// synchronous closure here.
pub fn using_interactive_stdin<T>(body: impl FnOnce(&mut InteractiveStdin) -> T) -> Result<T, String> {
    let mut terminal = resolve_interactive_stdin(is_stdin_tty())?;
    let result = body(&mut terminal);
    terminal.cleanup();
    Ok(result)
}

/// `process.stdin.isTTY`: stdin is a character device we can read from
/// interactively. std cannot query the TTY bit directly; a FIFO/pipe stdin is
/// not a terminal, so `metadata` file-type detection stands in.
pub fn is_stdin_tty() -> bool {
    // On Windows assume interactive when running under a console (no portable
    // std check); elsewhere a TTY stdin is a character device, not a pipe/file.
    if cfg!(windows) {
        return true;
    }
    match std::fs::metadata("/dev/stdin") {
        Ok(meta) => {
            use std::os::unix::fs::FileTypeExt;
            let kind = meta.file_type();
            kind.is_char_device() && !kind.is_fifo()
        }
        Err(_) => false,
    }
}

// ---------------------------------------------------------------------------
// Model preferences (the `preferences()` helper backed by the TUI repository)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelPreferenceModel {
    pub provider_id: String,
    pub model_id: String,
}

/// `` `${providerID}/${modelID}` ``
pub fn model_preference_key(model: &ModelPreferenceModel) -> String {
    format!("{}/{}", model.provider_id, model.model_id)
}

/// `normalizeModelVariant`: explicit `"default"` clears the override.
pub fn normalize_model_variant(value: &str) -> Option<String> {
    if value == "default" {
        None
    } else {
        Some(value.to_string())
    }
}

/// The subset of `createModelPreferenceRepository` the mini host uses:
/// resolve and persist the per-model variant inside `<state>/model.json`.
pub struct ModelPreferenceRepository {
    file: PathBuf,
}

impl ModelPreferenceRepository {
    pub fn new(state_path: &str) -> Self {
        Self { file: Path::new(state_path).join("model.json") }
    }

    fn read_variant_map(&self) -> BTreeMap<String, String> {
        let text = match std::fs::read_to_string(&self.file) {
            Ok(text) => text,
            Err(_) => return BTreeMap::new(),
        };
        match crate_json::parse(&text) {
            Some(crate_json::Value::Object(fields)) => match fields.get("variant") {
                Some(crate_json::Value::Object(variants)) => variants
                    .iter()
                    .filter_map(|(k, v)| match v {
                        crate_json::Value::String(s) if !k.is_empty() && !s.is_empty() => {
                            Some((k.clone(), s.clone()))
                        }
                        _ => None,
                    })
                    .collect(),
                _ => BTreeMap::new(),
            },
            _ => BTreeMap::new(),
        }
    }

    fn write_variant_map(&self, variants: BTreeMap<String, String>) {
        let mut body = String::from("{\"variant\":{");
        for (index, (key, value)) in variants.iter().enumerate() {
            if index > 0 {
                body.push(',');
            }
            body.push_str(&crate_json::string(key));
            body.push(':');
            body.push_str(&crate_json::string(value));
        }
        body.push_str("}}");
        if let Some(dir) = self.file.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(&self.file, body);
    }

    /// `resolveVariant(model)`: normalized variant or `None`.
    pub fn resolve_variant(&self, model: Option<&ModelPreferenceModel>) -> Option<String> {
        let model = model?;
        self.read_variant_map()
            .get(&model_preference_key(model))
            .and_then(|value| normalize_model_variant(value))
    }

    /// `saveVariant(model, variant)`: `None` stores the explicit
    /// `"default"` marker, matching the original; write errors are ignored.
    pub fn save_variant(&self, model: Option<&ModelPreferenceModel>, variant: Option<String>) {
        let model = match model {
            Some(model) => model,
            None => return,
        };
        let mut variants = self.read_variant_map();
        let key = model_preference_key(model);
        match variant.as_deref().and_then(normalize_model_variant) {
            Some(value) => {
                variants.insert(key, value);
            }
            None => {
                variants.insert(key, "default".to_string());
            }
        }
        self.write_variant_map(variants);
    }
}

// ---------------------------------------------------------------------------
// Trace diagnostics
// ---------------------------------------------------------------------------

/// Diagnostics stamped into every trace record (`process.pid/cwd/argv`).
#[derive(Debug, Clone)]
pub struct Diagnostics {
    pub pid: u32,
    pub cwd: String,
    pub argv: Vec<String>,
}

/// The `createTrace` return value: appends one JSON line per event into
/// `<log>/direct/<stamp>-<pid>.jsonl` when `ROMACODE_DIRECT_TRACE` is set.
pub struct Trace {
    target: PathBuf,
    pid: u32,
}

impl Trace {
    /// `trace.write(type, data)`; `data` must already be JSON text (the
    /// original serialized arbitrary values with bigint stringification).
    pub fn write(&self, event_type: &str, data_json: &str) {
        let line = format!(
            "{{\"time\":{},\"pid\":{},\"type\":{},\"data\":{}}}\n",
            crate_json::string(&iso_now()),
            self.pid,
            crate_json::string(event_type),
            data_json
        );
        if let Some(dir) = self.target.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        use std::io::Write;
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(&self.target) {
            let _ = file.write_all(line.as_bytes());
        }
    }
}

/// `createTrace(logPath, diagnostics)`: `None` unless
/// `ROMACODE_DIRECT_TRACE` is truthy; otherwise prepares the log directory,
/// writes `latest.json`, and emits the initial `trace.start` record.
pub fn create_trace(log_path: &str, diagnostics: &Diagnostics) -> Option<Trace> {
    let enabled = std::env::var("ROMACODE_DIRECT_TRACE").ok()?;
    if enabled.is_empty() {
        return None;
    }
    let stamp = iso_now().chars().filter(|c| *c != '-' && *c != ':').collect::<String>();
    let target = Path::new(log_path).join("direct").join(format!("{stamp}-{}.jsonl", diagnostics.pid));
    let trace = Trace { target: target.clone(), pid: diagnostics.pid };
    let latest = Path::new(log_path).join("direct").join("latest.json");
    if let Some(dir) = latest.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let record = format!(
        "{{\"time\":{},\"pid\":{},\"cwd\":{},\"argv\":{},\"path\":{}}}\n",
        crate_json::string(&iso_now()),
        diagnostics.pid,
        crate_json::string(&diagnostics.cwd),
        crate_json::string_array(&diagnostics.argv),
        crate_json::string(&target.to_string_lossy())
    );
    let _ = std::fs::write(latest, record);
    trace.write(
        "trace.start",
        &format!(
            "{{\"argv\":{},\"cwd\":{},\"path\":{}}}",
            crate_json::string_array(&diagnostics.argv),
            crate_json::string(&diagnostics.cwd),
            crate_json::string(&target.to_string_lossy())
        ),
    );
    Some(trace)
}

// ---------------------------------------------------------------------------
// Host assembly
// ---------------------------------------------------------------------------

/// The `MiniHost` capability bundle handed to the mini frontend.
pub struct MiniHost {
    pub version: String,
    pub platform: String,
    pub home: String,
    pub show_timing: bool,
    pub trace: Option<Trace>,
    pub preferences: ModelPreferenceRepository,
    pub terminal: InteractiveStdin,
}

impl MiniHost {
    /// `startup.now()` — `performance.now()` equivalent.
    pub fn now_ms(&self) -> f64 {
        static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        let start = START.get_or_init(std::time::Instant::now);
        start.elapsed().as_secs_f64() * 1000.0
    }

    /// `stdout.write(value)`.
    pub fn write_stdout(&self, value: &str) {
        use std::io::Write;
        let mut out = std::io::stdout();
        let _ = out.write_all(value.as_bytes());
        let _ = out.flush();
    }
}

/// `createMiniHost({ terminal, directory, paths })`.
pub fn create_mini_host(
    terminal: InteractiveStdin,
    directory: &str,
    paths: &PathsForHost,
) -> MiniHost {
    let diagnostics = Diagnostics {
        pid: std::process::id(),
        cwd: directory.to_string(),
        argv: std::env::args().skip(1).collect(),
    };
    MiniHost {
        version: crate::version::ROMACODE_VERSION.to_string(),
        platform: platform_name(),
        home: paths.home.clone(),
        // `["1","true"].includes(ROMACODE_SHOW_TTFD?.toLowerCase() ?? "")`
        show_timing: matches!(
            std::env::var("ROMACODE_SHOW_TTFD").unwrap_or_default().to_lowercase().as_str(),
            "1" | "true"
        ),
        trace: create_trace(&paths.log, &diagnostics),
        preferences: ModelPreferenceRepository::new(&paths.state),
        terminal,
    }
}

#[derive(Debug, Clone, Default)]
pub struct PathsForHost {
    pub home: String,
    pub state: String,
    pub log: String,
}

/// `process.platform`
pub fn platform_name() -> String {
    if cfg!(windows) {
        "win32".to_string()
    } else if cfg!(target_os = "macos") {
        "darwin".to_string()
    } else {
        "linux".to_string()
    }
}

/// UTC ISO-8601 timestamp with millisecond precision.
pub fn iso_now() -> String {
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;
    let secs = ms.div_euclid(1000);
    let millis = ms.rem_euclid(1000);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        year,
        month,
        day,
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60,
        millis
    )
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// A minimal JSON value tree + parser + writer, standing in for the
/// `JSON.stringify`/persistence helpers the original imported.
pub mod crate_json {
    use std::collections::BTreeMap;

    #[derive(Debug, Clone, PartialEq)]
    pub enum Value {
        Null,
        Bool(bool),
        Number(f64),
        String(String),
        Array(Vec<Value>),
        Object(BTreeMap<String, Value>),
    }

    pub fn string(value: &str) -> String {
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

    pub fn string_array(values: &[String]) -> String {
        let items: Vec<String> = values.iter().map(|v| string(v)).collect();
        format!("[{}]", items.join(","))
    }

    /// Tolerant JSON parser (trailing commas and comments allowed, like the
    /// JSONC settings the original persisted through).
    pub fn parse(text: &str) -> Option<Value> {
        let bytes: Vec<char> = text.chars().collect();
        let mut pos = 0usize;
        skip_ws_comments(&bytes, &mut pos);
        let value = parse_value(&bytes, &mut pos)?;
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

    fn parse_value(chars: &[char], pos: &mut usize) -> Option<Value> {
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
                            return Some(Value::Object(map));
                        }
                        ',' => {
                            *pos += 1;
                            continue;
                        }
                        '"' => {}
                        _ => return None,
                    }
                    let key = match parse_value(chars, pos)? {
                        Value::String(key) => key,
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
                            return Some(Value::Array(items));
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
                        '"' => return Some(Value::String(out)),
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
            't' => {
                if chars.get(*pos..*pos + 4)?.iter().collect::<String>() == "true" {
                    *pos += 4;
                    Some(Value::Bool(true))
                } else {
                    None
                }
            }
            'f' => {
                if chars.get(*pos..*pos + 5)?.iter().collect::<String>() == "false" {
                    *pos += 5;
                    Some(Value::Bool(false))
                } else {
                    None
                }
            }
            'n' => {
                if chars.get(*pos..*pos + 4)?.iter().collect::<String>() == "null" {
                    *pos += 4;
                    Some(Value::Null)
                } else {
                    None
                }
            }
            _ => {
                let start = *pos;
                while *pos < chars.len()
                    && (chars[*pos].is_ascii_digit()
                        || matches!(chars[*pos], '-' | '+' | '.' | 'e' | 'E'))
                {
                    *pos += 1;
                }
                if start == *pos {
                    return None;
                }
                let text: String = chars[start..*pos].iter().collect();
                text.parse::<f64>().ok().map(Value::Number)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interactive_stdin_error_message() {
        // /dev/tty exists only under a controlling terminal; either branch is fine.
        match resolve_interactive_stdin(false) {
            Ok(_) => {}
            Err(message) => assert!(message.starts_with(INTERACTIVE_INPUT_ERROR)),
        }
    }

    #[test]
    fn variant_keys_and_normalization() {
        let model = ModelPreferenceModel { provider_id: "p".into(), model_id: "m".into() };
        assert_eq!(model_preference_key(&model), "p/m");
        assert_eq!(normalize_model_variant("default"), None);
        assert_eq!(normalize_model_variant("fast"), Some("fast".into()));
    }

    #[test]
    fn json_parse_object() {
        let value = crate_json::parse("{\"variant\":{\"p/m\":\"fast\",\"x\":null}}").unwrap();
        match value {
            crate_json::Value::Object(map) => assert_eq!(map.len(), 1),
            _ => panic!("expected object"),
        }
    }
}
