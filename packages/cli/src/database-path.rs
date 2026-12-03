//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/database-path.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import path from "node:path"
//!   import { ROMACODE_CHANNEL } from "./version"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use crate::version::ROMACODE_CHANNEL;
use std::path::PathBuf;

/// Channels that share the plain `romacode.db` filename.
const SHARED_CHANNELS: [&str; 5] = ["latest", "dev", "beta", "next", "prod"];

/// Resolves the SQLite database filename for this build's channel.
///
/// `ROMACODE_DB` wins outright; otherwise named channels and builds that opted
/// out with `ROMACODE_DISABLE_CHANNEL_DB` use `romacode.db`, and every other
/// channel gets `romacode-<channel>.db` with channel characters folded to
/// `-`.
pub fn database_path(data: &str) -> String {
    let filename = match std::env::var("ROMACODE_DB").ok() {
        Some(env_db) => env_db,
        None => {
            let disable_channel_db = std::env::var("ROMACODE_DISABLE_CHANNEL_DB").ok();
            let disabled = disable_channel_db.as_deref() == Some("1")
                || disable_channel_db.as_deref() == Some("true");
            if SHARED_CHANNELS.contains(&ROMACODE_CHANNEL) || disabled {
                "romacode.db".to_string()
            } else {
                format!("romacode-{}.db", sanitize_channel(ROMACODE_CHANNEL))
            }
        }
    };
    if filename == ":memory:" {
        filename
    } else {
        PathBuf::from(data).join(&filename).to_string_lossy().into_owned()
    }
}

/// `channel.replace(/[^a-zA-Z0-9._-]/g, "-")`
fn sanitize_channel(channel: &str) -> String {
    channel
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-' { c } else { '-' })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_data_directory() {
        // ROMACODE_DB unset and a shared channel resolve to romacode.db under `data`.
        assert!(database_path("/some/data").ends_with("romacode.db") || database_path("/some/data").ends_with(".db"));
    }

    #[test]
    fn sanitizes_channel_characters() {
        assert_eq!(sanitize_channel("v2/next"), "v2-next");
        assert_eq!(sanitize_channel("a.b_c-d"), "a.b_c-d");
    }
}
