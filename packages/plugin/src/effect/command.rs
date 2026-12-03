//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/effect/command.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { CommandApi } from "@romacode/client/effect/api"
//   import type { PromptInput } from "@romacode/schema/prompt-input"
//   import type { Session } from "@romacode/schema/session"
//   import type { SessionInbox } from "@romacode/schema/session-inbox"
//   import type { Effect } from "effect"
//   import type { Transform } from "./registration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandInvocation {
    pub sessionID: String /* Session.ID */,
    pub prompt: String /* PromptInput.Prompt */,
    pub delivery: String /* SessionInbox.Delivery */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandDefinition {
    pub name: String,
    pub description: Option<String>,
    pub execute: String /* (input: CommandInvocation) => Effect.Effect<void, unknown> */,
}
pub type CommandEditor = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandDomain {
    pub transform: String /* Transform<CommandEditor> */,
    pub reload: String /* () => Effect.Effect<void> */,
}
