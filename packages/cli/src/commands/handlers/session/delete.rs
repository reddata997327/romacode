//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/commands/handlers/session/delete.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { Romacode } from "@romacode/client"
//!   import { Service } from "@romacode/client/effect/service"
//!   import { Effect } from "effect"
//!   import { EOL } from "node:os"
//!   import { Commands } from "../../commands"
//!   import { Runtime } from "../../../framework/runtime"
//!   import { ServerConnection } from "../../../services/server-connection"
//!   import { errorMessage } from "../../../util/error"
//!
//! The client call is runtime-bound; the output protocol and error handling
//! (message to stderr, exit code 1) are implemented. Async Effect in the
//! original.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn eol() -> &'static str {
    if cfg!(windows) {
        "\r\n"
    } else {
        "\n"
    }
}

/// `errorMessage`: message strings pass through, anything else stringifies.
pub fn error_message(error: &str) -> String {
    error.to_string()
}

/// The handler: delete the session and confirm on stdout. The HTTP boundary
/// is expressed as a callback; failures write the message to stderr and set
/// the exit code (the original set `process.exitCode = 1` in a catch).
pub fn run(session_id: &str, remove: impl FnOnce(&str) -> Result<(), String>) -> i32 {
    match remove(session_id) {
        Ok(()) => {
            print!("Session {} deleted{}", session_id, eol());
            0
        }
        Err(error) => {
            eprint!("{}{}", error_message(&error), eol());
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn success_and_failure_paths() {
        let status = run("s-1", |id| {
            assert_eq!(id, "s-1");
            Ok(())
        });
        assert_eq!(status, 0);
        let status = run("s-2", |_| Err("boom".to_string()));
        assert_eq!(status, 1);
    }
}
