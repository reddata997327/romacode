//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/commands/handlers/serve.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { Effect, Option } from "effect"
//!   import { Commands } from "../commands"
//!   import { Runtime } from "../../framework/runtime"
//!   import { ServerProcess } from "../../server-process"
//!
//! Async Effect in the original; the flag combination rules are the portable
//! part and are implemented over the parsed CLI input.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use crate::server_process::{Mode, Options};

/// Parsed serve input (`Runtime.Input<typeof Commands.commands.serve>`).
#[derive(Debug, Clone, Default)]
pub struct ServeInput {
    pub hostname: Option<String>,
    pub port: Option<u16>,
    /// Repeatable `--cors` origins (empty when absent).
    pub cors: Vec<String>,
    pub service: bool,
    pub stdio: bool,
}

/// The handler: `--service` and `--stdio` cannot be combined; otherwise
/// translate the flags into `ServerProcess.Options`.
pub fn serve(input: &ServeInput) -> Result<Options, String> {
    if input.service && input.stdio {
        return Err("--service and --stdio cannot be combined".to_string());
    }
    Ok(Options {
        mode: if input.service {
            Mode::Service
        } else if input.stdio {
            Mode::Stdio
        } else {
            Mode::Default
        },
        hostname: input.hostname.clone(),
        port: input.port,
        cors: if input.cors.is_empty() { None } else { Some(input.cors.clone()) },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_service_with_stdio() {
        let input = ServeInput { service: true, stdio: true, ..Default::default() };
        assert_eq!(serve(&input).unwrap_err(), "--service and --stdio cannot be combined");
    }

    #[test]
    fn maps_modes() {
        assert_eq!(serve(&ServeInput { service: true, ..Default::default() }).unwrap().mode, Mode::Service);
        assert_eq!(serve(&ServeInput { stdio: true, ..Default::default() }).unwrap().mode, Mode::Stdio);
        assert_eq!(serve(&ServeInput::default()).unwrap().mode, Mode::Default);
    }

    #[test]
    fn empty_cors_becomes_none() {
        let options = serve(&ServeInput::default()).unwrap();
        assert!(options.cors.is_none());
        let options = serve(&ServeInput { cors: vec!["https://x".into()], ..Default::default() }).unwrap();
        assert_eq!(options.cors.unwrap(), vec!["https://x".to_string()]);
    }
}
