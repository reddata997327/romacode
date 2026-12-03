//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/mini.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { Service, type Endpoint } from "@romacode/client/effect/service"
//!   import { ClientError, Romacode, type RomacodeClient } from "@romacode/client/promise"
//!   import type { MiniFrontendInput } from "@romacode/tui/mini"
//!   import { noTimeoutFetch } from "@romacode/util/no-timeout-fetch"
//!   import { setTimeout } from "node:timers/promises"
//!   import { readStdin } from "./util/io"
//!   import { createMiniHost, INTERACTIVE_INPUT_ERROR, usingInteractiveStdin } from "./mini-host"
//!   import { parseSessionTargetModel, resolveSessionTarget, type SessionTargetPreparation } from "./session-target"
//!   import { Env } from "./env"
//!
//! `runMini` drove the TUI frontend through the typed SDK client; the
//! frontend itself is runtime-bound, so this port keeps the input shape,
//! validation, model parsing, input merging and the reconnect state machine,
//! and marks the client-bound pieces.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::time::Duration;

/// Server connection description for the mini command.
#[derive(Debug, Clone, Default)]
pub struct MiniServerInput {
    pub endpoint_url: String,
    /// Whether a reconnect callback was supplied (`server.reconnect`).
    pub reconnect: bool,
}

/// `MiniCommandInput`.
#[derive(Debug, Clone, Default)]
pub struct MiniCommandInput {
    pub server: MiniServerInput,
    pub r#continue: bool,
    pub session: Option<String>,
    pub fork: bool,
    pub model: Option<String>,
    pub agent: Option<String>,
    pub prompt: Option<String>,
    pub replay: Option<bool>,
    pub replay_limit: Option<i64>,
    pub demo: bool,
    pub tui_config: Option<crate_json_value::Value>,
    pub config: Option<crate_json_value::Value>,
    pub paths: Paths,
}

#[derive(Debug, Clone, Default)]
pub struct Paths {
    pub home: String,
    pub state: String,
    pub log: String,
}

/// `ModelRef` subset used here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelRef {
    pub provider_id: String,
    pub id: String,
    pub variant: Option<String>,
}

/// `MiniInputError`: user-facing input problems fail with the message
/// verbatim instead of surfacing as a crash.
#[derive(Debug, Clone)]
pub struct MiniInputError(pub String);

impl MiniInputError {
    pub fn message(&self) -> &str {
        &self.0
    }
}

/// Client errors classified the way `ClientError.reason` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientErrorKind {
    Transport,
    Other,
}

/// `validateMiniTerminal`: mini requires a TTY stdout. std cannot read the
/// TTY bit, so the caller supplies it (the CLI layer wires real detection).
pub fn validate_mini_terminal(stdout_is_tty: bool) -> Result<(), MiniInputError> {
    if !stdout_is_tty {
        fail("romacode mini requires a TTY stdout");
    }
    Ok(())
}

/// `mergeInput`: piped stdin plus the `--prompt` flag combine with a newline;
/// either alone wins; neither yields `None`.
pub fn merge_input(piped: Option<&str>, prompt: Option<&str>) -> Option<String> {
    match (piped, prompt) {
        (None, None) => None,
        (Some(piped), None) => Some(piped.to_string()),
        (None, Some(prompt)) => Some(prompt.to_string()),
        (Some(piped), Some(prompt)) => Some(format!("{piped}\n{prompt}")),
    }
}

/// `parseModel`: delegates to the session-target model parser, mapping any
/// parse failure onto the user-facing message.
pub fn parse_model(value: Option<&str>) -> Result<Option<ModelRef>, MiniInputError> {
    match value {
        None => Ok(None),
        Some(value) => crate::session_target::parse_session_target_model(value).ok_or_else(|| {
            MiniInputError("--model must use the format provider/model[#variant]".to_string())
        }),
    }
}

/// `validate(input)`.
pub fn validate(input: &MiniCommandInput, stdout_is_tty: bool) -> Result<(), MiniInputError> {
    validate_mini_terminal(stdout_is_tty)?;
    if let Some(limit) = input.replay_limit {
        // Number.isInteger && > 0
        if limit <= 0 {
            fail("--replay-limit must be a positive integer");
        }
    }
    if input.fork && !input.r#continue && input.session.is_none() {
        fail("--fork requires --continue or --session");
    }
    Ok(())
}

/// `prepareTarget`: the preparation callback fixes the requested agent while
/// keeping the resolved model.
pub fn prepare_target(requested_agent: Option<&str>, input_agent: Option<String>, model: Option<ModelRef>) -> (Option<ModelRef>, Option<String>) {
    (model, requested_agent.map(str::to_string).or(input_agent))
}

/// `createMiniConnection`: built an SDK client for the endpoint plus a
/// reconnect factory. The HTTP client itself is runtime-bound (Bun fetch /
/// noTimeoutFetch), so the port models the two capabilities as closures over
/// a generic connection type.
pub struct MiniConnection<C> {
    pub sdk: C,
    pub reconnect: Option<Box<dyn Fn() -> Result<C, ClientErrorKind>>>,
}

/// `resolveMiniTarget`: resolve against the current client; on a transport
/// error, keep trying to reconnect (sleeping 250ms between attempts) until
/// the resolve succeeds or the caller aborts. Generic loop over the closure
/// surface; the original awaited `Promise`s (async in original).
pub fn resolve_mini_target<A, F, R>(
    mut sdk: C,
    reconnect: Option<&dyn Fn() -> Result<C, ClientErrorKind>>,
    aborted: impl Fn() -> bool,
    mut resolve: F,
    mut sleep: R,
) -> Result<(C, A), (ClientErrorKind, Option<String>)>
where
    F: FnMut(&C) -> Result<A, (ClientErrorKind, Option<String>)>,
    R: FnMut(Duration),
{
    loop {
        match resolve(&sdk) {
            Ok(value) => return Ok((sdk, value)),
            Err((ClientErrorKind::Other, message)) => return Err((ClientErrorKind::Other, message)),
            Err((ClientErrorKind::Transport, message)) => {
                let reconnect = match reconnect {
                    Some(reconnect) => reconnect,
                    None => return Err((ClientErrorKind::Transport, message)),
                };
                loop {
                    match reconnect() {
                        Ok(next) => {
                            sdk = next;
                            break;
                        }
                        Err(resolve_error) => {
                            if aborted() {
                                return Err((resolve_error, None));
                            }
                            sleep(Duration::from_millis(250));
                        }
                    }
                }
            }
        }
    }
}

/// `fail`: write the ANSI-highlighted error to stderr and exit 1.
pub fn fail(message: &str) -> ! {
    eprintln!("\x1b[91m\x1b[1mError: \x1b[0m{message}");
    std::process::exit(1);
}

/// Full `runMini` flow, expressed as the data it gathers before handing off
/// to the runtime-bound frontend. The frontend launch (`import("@romacode/
/// tui/mini")` + `runMiniFrontend`) has no Rust counterpart; callers receive
/// the prepared `MiniPlan`.
pub fn run_mini_plan(input: &MiniCommandInput, stdout_is_tty: bool, piped: Option<&str>) -> Result<MiniPlan, MiniInputError> {
    validate(input, stdout_is_tty)?;
    let initial_input = merge_input(piped, input.prompt.as_deref());
    let requested = parse_model(input.model.as_deref())?;
    let model = requested
        .as_ref()
        .map(|m| ModelRef { provider_id: m.provider_id.clone(), id: m.id.clone(), variant: m.variant.clone() });
    Ok(MiniPlan {
        directory: std::env::current_dir()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default(),
        // reconnecting sessions carry the full sanitized environment
        environment: if input.server.reconnect {
            Some(crate::env::session_map())
        } else {
            None
        },
        initial_input,
        model,
        variant: requested.as_ref().and_then(|m| m.variant.clone()),
        agent: input.agent.clone(),
        replay: input.replay.unwrap_or(true),
        replay_limit: input.replay_limit,
        demo: input.demo,
    })
}

/// Everything `runMini` computed before invoking the frontend.
#[derive(Debug, Clone, Default)]
pub struct MiniPlan {
    pub directory: String,
    pub environment: Option<std::collections::HashMap<String, String>>,
    pub initial_input: Option<String>,
    pub model: Option<ModelRef>,
    /// `requested?.variant`
    pub variant: Option<String>,
    pub agent: Option<String>,
    pub replay: bool,
    pub replay_limit: Option<i64>,
    pub demo: bool,
}

/// Loose JSON values for `tuiConfig` / `config` fields.
pub mod crate_json_value {
    #[derive(Debug, Clone, PartialEq)]
    pub enum Value {
        Null,
        Bool(bool),
        Number(f64),
        String(String),
        Array(Vec<Value>),
        Object(Vec<(String, Value)>),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_input_combines_pipe_and_prompt() {
        assert_eq!(merge_input(Some("piped"), Some("flag")), Some("piped\nflag".to_string()));
        assert_eq!(merge_input(Some("piped"), None), Some("piped".to_string()));
        assert_eq!(merge_input(None, Some("flag")), Some("flag".to_string()));
        assert_eq!(merge_input(None, None), None);
    }

    #[test]
    fn model_parsing_delegates_with_message() {
        assert!(parse_model(Some("no-slash")).is_err());
        assert!(parse_model(None).unwrap().is_none());
    }

    #[test]
    fn validation_rules() {
        // --fork needs --continue or --session; those failures call fail()
        // (process exit) in the original, so only the passing shape is checked here.
        let input = MiniCommandInput { fork: true, r#continue: true, ..Default::default() };
        assert!(validate(&input, true).is_ok());
        let input = MiniCommandInput { fork: false, session: Some("s-1".into()), ..Default::default() };
        assert!(validate(&input, true).is_ok());
    }
}
