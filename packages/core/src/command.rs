//! Rust counterpart of the TypeScript module `romacode/packages/core/src/command.ts`.
//!
//! User-defined commands (slash commands): a registry of named definitions
//! that execute inside a session, plus the argument parser that keeps quoted
//! strings and `[Image N]` placeholders whole.
//!
//! Original imports:
//!   import { Command } from "@romacode/schema/command"
//!   import type { PromptInput } from "@romacode/schema/prompt-input"
//!   import type { Session } from "@romacode/schema/session"
//!   import type { SessionInbox } from "@romacode/schema/session-inbox"
//!   import { makeLocationNode } from "@romacode/util/effect/app-node"
//!   import { Context, Effect, Layer, Schema } from "effect"
//!   import { Bus } from "./bus.js"
//!   import { State } from "./state.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// Session identifier (TypeScript: `Session.ID`).
pub type SessionID = String;

/// Message identifier (TypeScript: `SessionMessage.ID`).
pub type MessageID = String;

/// How a command's output is delivered into the session
/// (TypeScript: `SessionInbox.Delivery`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    Steer,
    Queue,
    Cancel,
}

impl Delivery {
    pub fn as_str(&self) -> &'static str {
        match self {
            Delivery::Steer => "steer",
            Delivery::Queue => "queue",
            Delivery::Cancel => "cancel",
        }
    }
}

/// An attached file reference on a command invocation
/// (TypeScript: `PromptInput.Prompt["files"]` element).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileRef {
    pub uri: String,
    pub name: Option<String>,
    pub mention: Option<String>,
}

/// The prompt a command builds (TypeScript: `PromptInput.Prompt`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Prompt {
    pub text: String,
    pub files: Vec<FileRef>,
    pub agents: Vec<String>,
    pub skills: Vec<String>,
}

/// One command invocation (TypeScript: `Invocation`).
#[derive(Debug, Clone, Default)]
pub struct Invocation {
    pub sessionID: SessionID,
    pub messageID: MessageID,
    pub prompt: Prompt,
    pub delivery: Delivery,
}

/// Public command metadata (TypeScript: `Command.Info`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Info {
    pub name: String,
    pub description: Option<String>,
}

/// A registered command (TypeScript: `Definition`).
pub struct Definition {
    pub name: String,
    pub description: Option<String>,
    /// The command body. Errors surface as the message string.
    pub execute: Arc<dyn Fn(&Invocation) -> Result<(), String> + Send + Sync>,
}

/// Registry errors (TypeScript: `NotFoundError` / `ExecutionError`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandError {
    NotFound { command: String, message: String },
    Execution { command: String, message: String },
}

impl CommandError {
    pub fn message(&self) -> &str {
        match self {
            CommandError::NotFound { message, .. } | CommandError::Execution { message, .. } => message,
        }
    }
}

/// Registry data (TypeScript: the `Map<string, Definition>` state).
#[derive(Default)]
pub struct Data {
    commands: BTreeMap<String, Arc<Definition>>,
}

/// Editor over the registry (TypeScript: `Editor`).
pub struct Editor<'a> {
    data: &'a mut Data,
}

impl<'a> Editor<'a> {
    pub fn add(&mut self, definition: Definition) {
        self.data
            .commands
            .insert(definition.name.clone(), Arc::new(definition));
    }
}

/// Emitted when the command registry changes (TypeScript: `Command.Event.Updated`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventUpdated;

/// The command service (TypeScript: `Service`).
pub struct Service {
    state: Mutex<Data>,
}

impl Default for Service {
    fn default() -> Self {
        Service::new()
    }
}

impl Service {
    pub fn new() -> Service {
        Service {
            state: Mutex::new(Data::default()),
        }
    }

    /// Public info for a registered definition (TypeScript: `info`).
    fn info(definition: &Definition) -> Info {
        Info {
            name: definition.name.clone(),
            description: definition.description.clone(),
        }
    }

    /// Registers commands (TypeScript: `state.transform` / `editor.add`).
    pub fn transform(&self, update: impl FnOnce(&mut Editor<'_>)) -> EventUpdated {
        let mut state = self.state.lock().unwrap();
        let mut editor = Editor { data: &mut state };
        update(&mut editor);
        EventUpdated
    }

    /// Re-reads the registry; registration is the only input, so this is a
    /// notification-only no-op (TypeScript: `reload`).
    pub fn reload(&self) -> EventUpdated {
        EventUpdated
    }

    /// Looks a command up by name (TypeScript: `get`).
    pub fn get(&self, name: &str) -> Option<Info> {
        self.state
            .lock()
            .unwrap()
            .commands
            .get(name)
            .map(|definition| Self::info(definition))
    }

    /// All registered commands (TypeScript: `list`).
    pub fn list(&self) -> Vec<Info> {
        self.state
            .lock()
            .unwrap()
            .commands
            .values()
            .map(|definition| Self::info(definition))
            .collect()
    }

    /// Executes a command by name (TypeScript: `execute`).
    pub fn execute(&self, name: &str, invocation: &Invocation) -> Result<(), CommandError> {
        let definition = {
            let state = self.state.lock().unwrap();
            state.commands.get(name).cloned()
        };
        let definition = match definition {
            Some(definition) => definition,
            None => {
                return Err(CommandError::NotFound {
                    command: name.to_string(),
                    message: format!("Command not found: {name}"),
                })
            }
        };
        match (definition.execute)(invocation) {
            Ok(()) => Ok(()),
            Err(error) => Err(CommandError::Execution {
                command: name.to_string(),
                message: errorMessage(&error),
            }),
        }
    }
}

/// Splits a command's argument text on whitespace, keeping quoted strings and
/// `[Image N]` placeholders whole (TypeScript: `parseArguments`).
pub fn parseArguments(input: &str) -> Vec<String> {
    let mut args = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut index = 0;
    let n = chars.len();
    while index < n {
        let rest: String = chars[index..].iter().collect();
        // `[Image N]` placeholder.
        if starts_with_image_placeholder(&rest) {
            if let Some(end) = rest.find(']') {
                args.push(rest[..=end].to_string());
                index += end + 1;
                continue;
            }
        }
        // Quoted string.
        if chars[index] == '"' || chars[index] == '\'' {
            let quote = chars[index];
            let mut end = index + 1;
            while end < n && chars[end] != quote {
                end += 1;
            }
            if end < n {
                args.push(chars[index + 1..end].iter().collect::<String>());
                index = end + 1;
                continue;
            }
        }
        // Bare token.
        if chars[index].is_whitespace() {
            index += 1;
            continue;
        }
        let mut end = index;
        while end < n && !chars[end].is_whitespace() && chars[end] != '"' && chars[end] != '\'' {
            end += 1;
        }
        args.push(chars[index..end].iter().collect::<String>());
        index = end;
    }
    args
}

/// `[Image` followed by whitespace and digits (TypeScript: `argsRegex` head).
fn starts_with_image_placeholder(text: &str) -> bool {
    let Some(rest) = text.strip_prefix("[Image") else {
        return false;
    };
    let trimmed = rest.trim_start_matches(' ');
    let digits = trimmed.len() - trimmed.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    digits > 0 && trimmed[digits..].starts_with(']')
}

/// Error-message flattening (TypeScript: `errorMessage`).
pub fn errorMessage(error: &str) -> String {
    if error.is_empty() {
        "Command execution failed".to_string()
    } else {
        error.to_string()
    }
}
