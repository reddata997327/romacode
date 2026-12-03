//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/generate.ts`.
//!
//! Stateless text generation over a session's context: builds the request
//! (with or without history), sends it through the model client with retry,
//! records usage against the session, and, when an output schema is given,
//! forces the model to answer through a single `respond` tool call whose
//! arguments carry the structured output.
//!
//! Original imports:
//!   import type { FileSystem } from "../filesystem.js"
//!   import { AI, AIError, Message, SystemPart } from "@romacode/ai/effect"
//!   import { Effect, type JsonSchema } from "effect"
//!   import { Agent } from "../agent.js"
//!   import { Bus } from "../bus.js"
//!   import { Database } from "../database/database.js"
//!   import { Instance } from "../instance/service.js"
//!   import { Plugin } from "../plugin/service.js"
//!   import type { Instructions } from "../instructions/index.js"
//!   import { SessionContext } from "./context.js"
//!   import { SessionEvent } from "./event.js"
//!   import type { AgentNotFoundError } from "./error.js"
//!   import { SessionHistory } from "./history.js"
//!   import { SessionModelRequest } from "./model-request.js"
//!   import { ModelRetry } from "../model-retry.js"
//!   import type { Model } from "../model.js"
//!   import { Tool } from "@romacode/schema/tool"
//!   import type { Snapshot } from "../tool.js"
//!   import type { SessionRunnerModel } from "./runner/model.js"
//!   import type { SessionSchema } from "./schema.js"
//!   import { SessionUsage } from "./usage.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::BTreeMap;

/// The forced tool a request with `output` answers through
/// (TypeScript: `OUTPUT_TOOL`).
pub const OUTPUT_TOOL: &str = "respond";

/// One content part of a message (TypeScript: `Message` content).
#[derive(Debug, Clone, PartialEq)]
pub enum Part {
    Text(String),
    /// Reasoning trace text.
    Reasoning(String),
    /// A tool call the model made.
    ToolCall { id: String, name: String, input: String },
    /// A tool result returned to the model.
    ToolResult { id: String, output: String },
}

/// One LLM message (TypeScript: `Message`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Message {
    pub role: Role,
    pub content: Vec<Part>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Role {
    #[default]
    User,
    Assistant,
    System,
}

impl Message {
    /// A user message (TypeScript: `Message.user`).
    pub fn user(text: impl Into<String>) -> Message {
        Message {
            role: Role::User,
            content: vec![Part::Text(text.into())],
        }
    }

    /// A system message (TypeScript: `Message.system`).
    pub fn system(text: impl Into<String>) -> Message {
        Message {
            role: Role::System,
            content: vec![Part::Text(text.into())],
        }
    }

    /// The concatenated text of a message (TypeScript: `Message.text`).
    pub fn text(&self) -> String {
        self.content
            .iter()
            .filter_map(|part| match part {
                Part::Text(text) | Part::Reasoning(text) => Some(text.clone()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("")
    }

    /// The tool calls a message made (TypeScript: `Message.toolCalls`).
    pub fn toolCalls(&self) -> Vec<(String, String, String)> {
        self.content
            .iter()
            .filter_map(|part| match part {
                Part::ToolCall { id, name, input } => Some((id.clone(), name.clone(), input.clone())),
                _ => None,
            })
            .collect()
    }
}

/// A tool definition offered to the request (TypeScript: the snapshot
/// definitions).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub inputSchema: String,
}

/// A prepared request (TypeScript: `context.request.generate` result).
#[derive(Debug, Clone, Default)]
pub struct Prepared {
    pub session: crate::session::Info,
    /// The resolved model reference.
    pub model: String,
    pub system: Vec<String>,
    pub tools: Vec<ToolDefinition>,
    pub messages: Vec<Message>,
    /// The forced tool call, when an output schema is set.
    pub toolChoice: Option<String>,
}

/// The response the model client answers with.
#[derive(Debug, Clone, Default)]
pub struct Response {
    pub message: Message,
    pub tokens: TokenUsage,
}

/// Token usage counters (TypeScript: `SessionUsage.Recorded`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TokenUsage {
    pub input: i64,
    pub output: i64,
    pub reasoning: i64,
    pub cache_read: i64,
    pub cache_write: i64,
    pub cost: f64,
}

/// Generate input (TypeScript: `Input`).
#[derive(Debug, Clone, Default)]
pub struct Input {
    pub session: crate::session::Info,
    pub prompt: String,
    /// Without history, the request carries only `system` and `prompt`, not
    /// the session's instructions or messages.
    pub history: Option<bool>,
    pub system: Option<String>,
    /// Serve this request with another model than the session's.
    pub model: Option<String>,
    /// A JSON Schema with an object root. The model must answer by calling
    /// `respond` with matching arguments.
    pub output: Option<String>,
}

/// The result (TypeScript: `Result`).
#[derive(Debug, Clone, Default)]
pub struct Result {
    pub text: String,
    /// With `output`, the arguments the model passed to the forced output
    /// tool, not yet checked against the schema.
    pub output: Option<String>,
    pub usage: TokenUsage,
}

/// Generate failure (TypeScript: the `Error` union).
#[derive(Debug, Clone, PartialEq)]
pub enum GenerateError {
    AgentNotFound { agent: String },
    InitializationBlocked,
    Model { message: String },
    Transport { message: String },
    DirectoryNotFound { directory: String },
}

/// Only the output tool, so the model has nothing else to call; the forced
/// choice makes it answer through it (TypeScript: `outputTools`).
pub fn outputTools(schema: &str) -> Vec<ToolDefinition> {
    vec![ToolDefinition {
        name: OUTPUT_TOOL.to_string(),
        description: "Return your answer by calling this tool.".to_string(),
        inputSchema: schema.to_string(),
    }]
}

/// Detects the tool-choice rejection a gateway answers with
/// (TypeScript: `isToolChoiceRejected`).
pub fn isToolChoiceRejected(parameter: Option<&str>, message: &str, body: Option<&str>) -> bool {
    if let Some(parameter) = parameter {
        if parameter == "tool_choice" || parameter == "toolChoice" {
            return true;
        }
    }
    let combined = match body {
        Some(body) => format!("{message}\n{body}"),
        None => message.to_string(),
    };
    let lowered = combined.to_ascii_lowercase();
    lowered.contains("tool_choice")
        || lowered.contains("toolchoice")
        || lowered.contains("tool choice")
}

/// The fallback system nudge used when a named toolChoice is rejected
/// (TypeScript: the catchIf fallback request).
pub fn toolChoiceFallbackSystem() -> String {
    format!("Return your answer by calling the `{OUTPUT_TOOL}` tool.")
}

/// Builds the no-history request (TypeScript: the `history === false`
/// branch): only `system` and `prompt`, plus the forced output tool when set.
pub fn buildRequest(input: &Input, model: &str, agent: &str) -> Prepared {
    let mut system: Vec<String> = Vec::new();
    if let Some(system_text) = &input.system {
        system.push(system_text.clone());
    }
    let mut messages = vec![Message::user(input.prompt.clone())];
    if input.output.is_some() {
        messages.push(Message::system(toolChoiceFallbackSystem()));
    }
    Prepared {
        session: input.session.clone(),
        model: model.to_string(),
        system,
        tools: input
            .output
            .as_deref()
            .map(outputTools)
            .unwrap_or_default(),
        messages,
        toolChoice: input
            .output
            .as_ref()
            .map(|_| OUTPUT_TOOL.to_string()),
    }
}

/// Records usage against the session (TypeScript: `SessionUsage.record`).
pub fn recordUsage(response: &Response, cost_per_million: f64) -> TokenUsage {
    let tokens = response.tokens;
    TokenUsage {
        input: tokens.input,
        output: tokens.output,
        reasoning: tokens.reasoning,
        cache_read: tokens.cache_read,
        cache_write: tokens.cache_write,
        cost: (tokens.input + tokens.cache_read + tokens.cache_write) as f64 / 1_000_000.0 * cost_per_million,
    }
}

/// Extracts the result from a response (TypeScript: the final `return`).
pub fn toResult(response: &Response, usage: TokenUsage, with_output: bool) -> Result {
    let output = if with_output {
        response
            .message
            .toolCalls()
            .into_iter()
            .find(|(_, name, _)| name == OUTPUT_TOOL)
            .map(|(_, _, input)| input)
    } else {
        None
    };
    Result {
        text: response.message.text(),
        output,
        usage,
    }
}

/// The session-generation pipeline (TypeScript: `generate`). The transport
/// layer sends the request; this builds the payloads and maps results.
pub fn generate(input: &Input, model: &str, agent: &str) -> std::result::Result<Result, GenerateError> {
    if input.session.agent.is_none() && agent.is_empty() {
        return Err(GenerateError::AgentNotFound {
            agent: agent.to_string(),
        });
    }
    let prepared = buildRequest(input, model, agent);
    // The send step and the tool-choice fallback are transport concerns; the
    // mirror reports an unconfigured transport as a model error.
    Err(GenerateError::Model {
        message: format!(
            "no transport bound for {}/{}",
            prepared.session.id, prepared.model
        ),
    })
}

/// Rebuilds provider metadata without undefined fields
/// (TypeScript: `plainJson` in `generate.ts`). BTreeMap-based payloads
/// cannot carry undefined, so the conversion is the identity.
pub fn plainJson(value: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    value.clone()
}
