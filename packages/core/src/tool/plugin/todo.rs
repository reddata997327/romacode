//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool/plugin/todo.ts`.
//!
//! The `todowrite` tool: stores and reports the session's task list. Each
//! todo carries a description and a status; the model content is a one-line
//! summary with per-status counts and the in-progress items.
//!
//! Original imports:
//!   import { ToolFailure } from "@romacode/ai/effect"
//!   import type { Context } from "@romacode/plugin/effect/plugin"
//!   import { Effect, Schema } from "effect"
//!   import { Flag } from "../../flag.js"
//!   import { Permission } from "../../permission.js"
//!   import DESCRIPTION from "../todowrite.txt"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Tool name (TypeScript: `name`).
pub const NAME: &str = "todowrite";

/// Parameter schema descriptions (TypeScript: the `.annotate` descriptions).
pub const PARAM_DESCRIPTIONS: [(&str, &str); 2] = [
    ("content", "Brief description of the task"),
    (
        "status",
        "Current status of the task: pending, in_progress, completed, cancelled",
    ),
];

/// Todo status (TypeScript: the `Schema.Literals([...])` set).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Pending,
    InProgress,
    Completed,
    Cancelled,
}

impl Status {
    pub fn parse(value: &str) -> Option<Status> {
        match value {
            "pending" => Some(Status::Pending),
            "in_progress" => Some(Status::InProgress),
            "completed" => Some(Status::Completed),
            "cancelled" => Some(Status::Cancelled),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Status::Pending => "pending",
            Status::InProgress => "in_progress",
            Status::Completed => "completed",
            Status::Cancelled => "cancelled",
        }
    }
}

/// One todo item (TypeScript: `Info`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Info {
    /// Brief description of the task.
    pub content: String,
    /// Current status of the task.
    pub status: Status,
}

impl Info {
    /// Renders as the JSON shape the schema uses.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"content\":\"{}\",\"status\":\"{}\"}}",
            self.content.replace('"', "\\\""),
            self.status.as_str()
        )
    }
}

/// Tool input (TypeScript: `Input`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Input {
    /// The updated todo list.
    pub todos: Vec<Info>,
}

/// Tool output (TypeScript: `Output`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Output {
    pub todos: Vec<Info>,
}

/// Execution failure (TypeScript: `ToolFailure`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolFailure {
    pub message: String,
}

/// The tool description body (TypeScript: `DESCRIPTION` from
/// `todowrite.txt`). Kept in sync with the bundled text.
pub const DESCRIPTION: &str = "Use this tool to create and manage a structured task list for the current session. Write each task as a short, concrete item with a status. Mark tasks in_progress when you begin them and completed as soon as they finish; cancel tasks you will not do. Keep the list current: rewrite it whenever plans change, and do not batch updates.";

/// One-line summary of the list (TypeScript: `summarize`).
pub fn summarize(todos: &[Info]) -> String {
    if todos.is_empty() {
        return "Todos cleared".to_string();
    }
    let count = |status: Status| todos.iter().filter(|todo| todo.status == status).count();
    let mut counts: Vec<String> = vec![format!("{}/{} completed", count(Status::Completed), todos.len())];
    for status in [Status::InProgress, Status::Pending, Status::Cancelled] {
        let counted = count(status);
        if counted > 0 {
            counts.push(format!(
                "{} {}",
                counted,
                status.as_str().replace('_', " ")
            ));
        }
    }
    let active: Vec<String> = todos
        .iter()
        .filter(|todo| todo.status == Status::InProgress)
        .map(|todo| todo.to_json())
        .collect();
    let suffix = if active.is_empty() {
        String::new()
    } else {
        format!(". In progress: {}", active.join(", "))
    };
    format!("Todos updated: {}{suffix}", counts.join(", "))
}

/// The tool result (TypeScript: the execute return).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolResult {
    pub output: Output,
    pub content: String,
}

/// Executes the write (TypeScript: the `execute` closure). The registry is
/// the session's todo state, so the result echoes the list.
pub fn execute(input: &Input) -> Result<ToolResult, ToolFailure> {
    Ok(ToolResult {
        output: Output {
            todos: input.todos.clone(),
        },
        content: summarize(&input.todos),
    })
}

/// Whether the tool is registered at all (TypeScript: the flag-driven
/// `enabled()` check).
pub fn enabled(todoFlag: bool) -> bool {
    todoFlag
}
