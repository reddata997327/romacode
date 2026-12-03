//! Rust counterpart of the TypeScript module `romacode/packages/util/src/base64.ts`.
//!
//! Original imports: none (module-local only). The native codecs
//! (Chromium 140, Firefox 133, Safari 18.2) are replaced by a portable
//! std-only implementation; there is no faster native path to probe for.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Encodes bytes as standard base64.
pub fn bytesToBase64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity((bytes.len() + 2) / 3 * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(ALPHABET[(n >> 18) as usize & 63] as char);
        out.push(ALPHABET[(n >> 12) as usize & 63] as char);
        if chunk.len() > 1 {
            out.push(ALPHABET[(n >> 6) as usize & 63] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(ALPHABET[n as usize & 63] as char);
        } else {
            out.push('=');
        }
    }
    out
}

/// Decodes standard base64 into bytes. Invalid input yields `None`.
pub fn base64ToBytes(value: &str) -> Option<Vec<u8>> {
    let mut vals: Vec<u32> = Vec::with_capacity(value.len());
    for ch in value.chars() {
        if ch == '=' || ch == '\n' || ch == '\r' {
            continue;
        }
        let idx = ALPHABET.iter().position(|&c| c as char == ch)? as u32;
        vals.push(idx);
    }
    let mut out = Vec::with_capacity(vals.len() * 3 / 4);
    for chunk in vals.chunks(4) {
        let mut n = chunk[0];
        for v in chunk.iter().skip(1) {
            n = (n << 6) | v;
        }
        let bytes: Vec<u8> = match chunk.len() {
            4 => vec![(n >> 16) as u8, (n >> 8) as u8, n as u8],
            3 => vec![(n >> 10) as u8, (n >> 2) as u8],
            2 => vec![(n >> 4) as u8],
            _ => return None,
        };
        out.extend_from_slice(&bytes);
    }
    Some(out)
}
