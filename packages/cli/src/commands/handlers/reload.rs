//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/commands/handlers/reload.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { EOL } from "node:os"
//!   import { Effect } from "effect"
//!   import { Romacode } from "@romacode/client"
//!   import { Service } from "@romacode/client/effect/service"
//!   import { Commands } from "../commands"
//!   import { Runtime } from "../../framework/runtime"
//!   import { ServerConnection } from "../../services/server-connection"
//!
//! The client call (`client.location.reload`) is runtime-bound; the success
//! output protocol is implemented. Async Effect in the original.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// The success line the handler writes.
pub const SUCCESS_LINE: &str = "Configuration reloaded";

pub fn eol() -> &'static str {
    if cfg!(windows) {
        "\r\n"
    } else {
        "\n"
    }
}

/// Handler body: reload the server's configuration and print the
/// confirmation. The HTTP boundary is summarized.
pub fn run(reload: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    reload()?;
    print!("{}{}", SUCCESS_LINE, eol());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_confirmation_after_reload() {
        let mut called = false;
        let result = run(|| {
            called = true;
            Ok(())
        });
        assert!(result.is_ok());
        assert!(called);
    }
}
