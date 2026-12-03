//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/command.ts`.
//!
// Original imports:
//   import { Command } from "@romacode/core/command"
//   import { HttpApiBuilder } from "effect/http-api"
//   import { Api } from "../api"
//   import { response } from "../location"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const COMMAND_GROUP_TAG: &str = "server.command";

type Result<T> = std::result::Result<T, String>;

/// A user-defined command from `Command.Service.list()`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandInfo {
    pub name: String,
    pub template: String,
    pub description: Option<String>,
    pub agent: Option<String>,
    pub model: Option<String>,
    pub subtask: bool,
}

/// `Command.Service` stand-in.
#[derive(Debug, Clone, Default)]
pub struct CommandServiceStub {
    inner: Vec<CommandInfo>,
}

impl CommandServiceStub {
    pub fn list(&self) -> Vec<CommandInfo> {
        self.inner.clone()
    }
}

/// The `server.command` handler group: a single `command.list` operation
/// wrapped in the standard `response(...)` envelope.
#[derive(Debug, Clone, Default)]
pub struct CommandHandler {
    pub command: CommandServiceStub,
}

/// Operation descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOperation {
    pub id: &'static str,
    pub method: &'static str,
    pub path: &'static str,
}

pub static COMMAND_OPERATIONS: &[CommandOperation] =
    &[CommandOperation { id: "command.list", method: "GET", path: "/command" }];

impl CommandHandler {
    /// `handlers.handle("command.list", () =>
    ///   response(Command.Service.use((command) => command.list())))`
    pub fn command_list(&self) -> Result<Vec<CommandInfo>> {
        Ok(self.command.list())
    }
}
