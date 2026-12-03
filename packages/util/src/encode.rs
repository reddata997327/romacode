//! Rust counterpart of the TypeScript module `romacode/packages/util/src/encode.ts`.
//!
//! Original imports: none (module-local only).

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

const URL_ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// `base64Encode(value)` - UTF-8 bytes of the string, base64url-encoded with
/// padding stripped (`+` -> `-`, `/` -> `_`, `=` removed).
pub fn base64Encode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = String::with_capacity((bytes.len() + 2) / 3 * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(URL_ALPHABET[(n >> 18) as usize & 63] as char);
        out.push(URL_ALPHABET[(n >> 12) as usize & 63] as char);
        if chunk.len() > 1 {
            out.push(URL_ALPHABET[(n >> 6) as usize & 63] as char);
        }
        if chunk.len() > 2 {
            out.push(URL_ALPHABET[n as usize & 63] as char);
        }
    }
    out
}

/// `base64Decode(value)` - inverse of `base64Encode`. Invalid input yields `None`.
pub fn base64Decode(value: &str) -> Option<String> {
    let mut vals: Vec<u32> = Vec::with_capacity(value.len());
    for ch in value.chars() {
        let idx = URL_ALPHABET.iter().position(|&c| c as char == ch)? as u32;
        vals.push(idx);
    }
    let mut bytes = Vec::with_capacity(vals.len() * 3 / 4);
    for chunk in vals.chunks(4) {
        let mut n = chunk[0];
        for v in chunk.iter().skip(1) {
            n = (n << 6) | v;
        }
        match chunk.len() {
            4 => {
                bytes.push((n >> 16) as u8);
                bytes.push((n >> 8) as u8);
                bytes.push(n as u8);
            }
            3 => {
                bytes.push((n >> 10) as u8);
                bytes.push((n >> 2) as u8);
            }
            2 => bytes.push((n >> 4) as u8),
            _ => return None,
        }
    }
    String::from_utf8(bytes).ok()
}

/// `checksum(content)` - FNV-1a over UTF-16 code units (the original iterates
/// `charCodeAt`, so surrogate pairs split; this mirror iterates UTF-16 units
/// to reproduce the same values for BMP text), base-36 encoded.
pub fn checksum(content: &str) -> Option<String> {
    if content.is_empty() {
        return None;
    }
    let units: Vec<u16> = content.encode_utf16().collect();
    let mut hash: u32 = 0x811c9dc5;
    for unit in units {
        hash ^= unit as u32;
        hash = hash.wrapping_mul(0x01000193);
    }
    Some(to_base36(hash))
}

/// `sampledChecksum(content, limit = 500_000)` - FNV over five 4 KiB windows
/// for large inputs, prefixed by the total length.
pub fn sampledChecksum(content: &str, limit: usize) -> Option<String> {
    let limit = if limit == 0 { 500_000 } else { limit };
    let units: Vec<u16> = content.encode_utf16().collect();
    if units.is_empty() {
        return None;
    }
    if units.len() <= limit {
        return checksum(content);
    }
    let size = 4096usize;
    let points = [
        0usize,
        (units.len() as f64 * 0.25).floor() as usize,
        (units.len() as f64 * 0.5).floor() as usize,
        (units.len() as f64 * 0.75).floor() as usize,
        units.len(),
    ];
    let mut parts: Vec<String> = Vec::with_capacity(points.len());
    for point in points {
        let start = (point.saturating_sub(size / 2)).min(units.len().saturating_sub(size));
        let end = (start + size).min(units.len());
        let slice: String = String::from_utf16_lossy(&units[start..end]);
        parts.push(checksum(&slice).unwrap_or_default());
    }
    Some(format!("{}:{}", units.len(), parts.join(":")))
}

/// `(hash >>> 0).toString(36)`.
fn to_base36(value: u32) -> String {
    const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    if value == 0 {
        return "0".to_string();
    }
    let mut out = Vec::new();
    let mut n = value;
    while n > 0 {
        out.push(DIGITS[(n % 36) as usize] as char);
        n /= 36;
    }
    out.into_iter().rev().collect()
}
