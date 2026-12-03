//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/env.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { Config } from "effect"
//!
//! Every environment variable the CLI reads, in one place. Consumers call
//! these helpers instead of touching `std::env` directly so the full surface
//! stays visible and redacted where secret. (The original exposed the server
//! password through an Effect `Config.Redacted` value; this port reads the
//! same variables lazily and never logs them.)

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Legacy variable still honored for the server password.
pub const ROMACODE_PASSWORD_VAR: &str = "ROMACODE_PASSWORD";
/// Current variable for the server password.
pub const ROMACODE_SERVER_PASSWORD_VAR: &str = "ROMACODE_SERVER_PASSWORD";

/// The romacode server password: sent by clients connecting to an explicit
/// `--server`, and adopted by a manually run or standalone server. The legacy
/// name is still honored. Async/Effect `Config` in the original; plain
/// synchronous read here.
pub fn password() -> Option<String> {
    if let Some(current) = std::env::var(ROMACODE_PASSWORD_VAR).ok() {
        return Some(current);
    }
    std::env::var(ROMACODE_SERVER_PASSWORD_VAR).ok()
}

/// The environment a reconnecting session should inherit: every variable of
/// the current process except the password variables, so secrets never travel
/// with a session payload.
pub fn session() -> Vec<(String, String)> {
    std::env::vars()
        .filter(|(key, _)| key != ROMACODE_PASSWORD_VAR && key != ROMACODE_SERVER_PASSWORD_VAR)
        .collect()
}

/// `session()` as a map, matching the original `Object.fromEntries` shape.
pub fn session_map() -> std::collections::HashMap<String, String> {
    session().into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_map_is_hashable_output() {
        let map = session_map();
        assert!(map.iter().all(|(k, _)| k != ROMACODE_PASSWORD_VAR));
        assert!(map.iter().all(|(k, _)| k != ROMACODE_SERVER_PASSWORD_VAR));
    }
}
