//! Rust counterpart of the TypeScript module `romacode/packages/util/src/uuid.ts`.
//!
//! Original imports: none (module-local only).

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::time::{SystemTime, UNIX_EPOCH};

/// `fallback()` - `Math.random().toString(16).slice(2)`: hex digits from a
/// time-seeded xorshift, since the standard library has no RNG.
fn fallback() -> String {
    let mut seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9e3779b97f4a7c15);
    if seed == 0 {
        seed = 0x9e3779b97f4a7c15;
    }
    seed ^= seed << 13;
    seed ^= seed >> 7;
    seed ^= seed << 17;
    let mut out = String::with_capacity(32);
    let mut state = seed;
    for _ in 0..8 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        out.push_str(&format!("{:04x}", (state >> 16) as u16));
    }
    out
}

/// `uuid()` - an RFC 4122 v4-shaped UUID string. The original prefers
/// `crypto.randomUUID` when a secure context provides it and falls back to
/// hex digits otherwise; the std-only mirror has no CSPRNG, so it always
/// derives hex digits from clock entropy and then stamps the v4 version and
/// variant bits, exactly like the fallback path shape.
pub fn uuid() -> String {
    let hex = fallback();
    let mut chars: Vec<char> = hex.chars().collect();
    chars.resize(32, '0');
    // version 4
    chars[12] = '4';
    // variant: one of 8, 9, a, b
    let variant_char = (8 + ((hex.as_bytes()[0] as usize) % 4)) as u8;
    chars[16] = char::from_digit(variant_char as u32 % 16, 16)
        .map(|c| c.to_ascii_uppercase().to_ascii_lowercase())
        .unwrap_or('8');
    let s: String = chars.into_iter().collect();
    format!(
        "{}-{}-{}-{}-{}",
        &s[0..8],
        &s[8..12],
        &s[12..16],
        &s[16..20],
        &s[20..32]
    )
}
