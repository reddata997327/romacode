//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/session-id.ts`.
//!
//! Original imports:
//!   import { Schema } from "effect"
//!   import { descending } from "./identifier.js"
//!   import { statics } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// ---------------------------------------------------------------------------
// SessionID
// ---------------------------------------------------------------------------

/// `SessionID` - a branded session identifier string starting with `ses`
/// (canonical form `ses_` + descending timestamp identifier).
pub type SessionID = String;

/// Timestamp identifier from `./identifier.js` (descending variant), inlined
/// for self-containment. Descending identifiers sort newest-first.
fn descending() -> String {
    use std::sync::Mutex;
    use std::time::{SystemTime, UNIX_EPOCH};
    static STATE: Mutex<(i64, u64)> = Mutex::new((0, 0));
    const CHARS: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
    const LENGTH: usize = 26;
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let mut state = STATE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if timestamp != state.0 {
        state.0 = timestamp;
        state.1 = 0;
    }
    state.1 += 1;
    // current = timestamp * 0x1000 + counter; descending inverts the bits.
    let current: i128 = (timestamp as i128) * 0x1000 + (state.1 as i128);
    let value: i128 = !current;
    let mut out = String::with_capacity(LENGTH);
    for index in 0..6 {
        let byte = ((value >> (40 - 8 * index)) & 0xff) as u8;
        out.push_str(&format!("{:02x}", byte));
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as u64)
        .unwrap_or(0);
    let mut seed = nanos ^ (timestamp as u64).rotate_left(23);
    for _ in 0..(LENGTH - 12) {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        out.push(CHARS[((seed & 0xff) % 62) as usize] as char);
    }
    out
}

/// `SessionID.create` static: `"ses_" + descending()`.
pub fn create() -> SessionID {
    format!("ses_{}", descending())
}

/// Validation sketch: `SessionID` must start with `ses`.
pub fn validate(value: &str) -> Result<(), String> {
    if value.starts_with("ses") {
        Ok(())
    } else {
        Err(format!("invalid session id: {value}"))
    }
}
