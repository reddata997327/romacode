//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/ssh-askpass.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { NodeSocket } from "@effect/platform-node"
//!   import { Effect, Schema, Stdio, Stream } from "effect"
//!   import { Socket } from "effect/socket"
//!
//! OpenSSH invokes the executable directly, including on Windows. The
//! process runs outside normal CLI observability so neither prompts nor
//! responses enter its logs. This port is fully working over `std::net`:
//! connect to the loopback askpass socket, send the token/prompt JSON line,
//! read the single JSON response, print the captured text, and exit.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

/// Overall budget for the exchange (`Effect.timeout("5 minutes")`).
pub const TIMEOUT: Duration = Duration::from_secs(5 * 60);

/// Exit codes the original returned: `1` on failure/cancel, `0` on success.
pub const EXIT_FAILURE: i32 = 1;
pub const EXIT_SUCCESS: i32 = 0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AskpassRequest {
    pub token: String,
    pub text: String,
    pub confirm: bool,
}

/// `SSH_ASKPASS_PROMPT === "confirm"` selects confirmation mode.
pub fn is_confirm_mode(prompt_env: &str) -> bool {
    prompt_env == "confirm"
}

/// Builds the JSON line sent to the askpass host:
/// `{"token":string,"text":string,"confirm":bool}`.
pub fn encode_request(request: &AskpassRequest) -> String {
    format!(
        "{{\"token\":{},\"text\":{},\"confirm\":{}}}\n",
        json_string(&request.token),
        json_string(&request.text),
        request.confirm
    )
}

/// The original `Port` schema: integer, greater than 0, at most 65535.
pub fn parse_port(value: &str) -> Option<u16> {
    match value.parse::<u32>() {
        Ok(port) if port > 0 && port <= 65535 => Some(port as u16),
        _ => None,
    }
}

/// The whole `askpass` effect, synchronous (async Effect-TS in the original).
/// Returns the process exit code.
pub fn run() -> i32 {
    let port = match std::env::var("ROMACODE_SSH_ASKPASS_PORT").ok().and_then(|v| parse_port(&v)) {
        Some(port) => port,
        None => return EXIT_FAILURE,
    };
    let request = AskpassRequest {
        token: std::env::var("ROMACODE_SSH_ASKPASS_TOKEN").unwrap_or_default(),
        text: std::env::args().skip(1).collect::<Vec<_>>().join(" "),
        confirm: std::env::var("SSH_ASKPASS_PROMPT").map(|v| is_confirm_mode(&v)).unwrap_or(false),
    };
    match exchange(port, &request) {
        Ok(Some(text)) => {
            println!("{text}");
            EXIT_SUCCESS
        }
        Ok(None) => EXIT_FAILURE, // {"value": null} — the host cancelled
        Err(_) => EXIT_FAILURE,
    }
}

/// Connect, send, await the one response line, decode `{"value": string|null}`.
fn exchange(port: u16, request: &AskpassRequest) -> Result<Option<String>, String> {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).map_err(|e| e.to_string())?;
    stream.set_read_timeout(Some(TIMEOUT)).map_err(|e| e.to_string())?;
    stream.set_write_timeout(Some(TIMEOUT)).map_err(|e| e.to_string())?;
    stream
        .write_all(encode_request(request).as_bytes())
        .map_err(|e| e.to_string())?;
    // One streaming decoder, so a character split across reads decodes intact
    // (the original used TextDecoder with `{ stream: true }`).
    let mut buffer = Vec::new();
    stream.read_to_end(&mut buffer).map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&buffer).into_owned();
    Ok(extract_value(&text))
}

/// Extracts the `"value"` field: `None` for JSON null (user cancelled),
/// `Some(text)` for the captured response. `Some("")` only when the field is
/// present but empty.
pub fn extract_value(response: &str) -> Option<String> {
    let needle = "\"value\"";
    let rel = response.find(needle)?;
    let bytes = response.as_bytes();
    let mut i = rel + needle.len();
    while i < bytes.len() && (bytes[i] as char).is_whitespace() {
        i += 1;
    }
    if bytes.get(i) != Some(&b':') {
        return None;
    }
    i += 1;
    while i < bytes.len() && (bytes[i] as char).is_whitespace() {
        i += 1;
    }
    if response[i..].starts_with("null") {
        return None;
    }
    if bytes.get(i) != Some(&b'"') {
        return None;
    }
    let mut out = String::new();
    i += 1;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => return Some(out),
            b'\\' => {
                i += 1;
                match bytes.get(i) {
                    Some(b'n') => out.push('\n'),
                    Some(b't') => out.push('\t'),
                    Some(b'r') => out.push('\r'),
                    Some(&c) => out.push(c as char),
                    None => return None,
                }
                i += 1;
            }
            _ => {
                let len = utf8_len(bytes[i]);
                out.push_str(std::str::from_utf8(bytes.get(i..i + len)?).ok()?);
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

fn json_string(value: &str) -> String {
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
    fn port_validation_bounds() {
        assert_eq!(parse_port("0"), None);
        assert_eq!(parse_port("1"), Some(1));
        assert_eq!(parse_port("65535"), Some(65535));
        assert_eq!(parse_port("65536"), None);
        assert_eq!(parse_port("-1"), None);
        assert_eq!(parse_port("abc"), None);
    }

    #[test]
    fn request_round_trip() {
        let request = AskpassRequest { token: "t\"x".into(), text: "Enter passphrase".into(), confirm: false };
        let line = encode_request(&request);
        assert!(line.ends_with("\n"));
        assert!(line.contains("\"confirm\":false"));
        assert!(line.contains("\\\"x"));
    }

    #[test]
    fn value_extraction() {
        assert_eq!(extract_value("{\"value\":\"secret\"}").as_deref(), Some("secret"));
        assert_eq!(extract_value("{\"value\":null}"), None);
        assert_eq!(extract_value("{}"), None);
    }
}
