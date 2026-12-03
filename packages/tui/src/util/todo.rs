//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/util/todo.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type {
//   import { isRecord } from "./record"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum TodoStatus {
    Pending,
    InProgress,
    Completed,
    Cancelled,
}
impl TodoStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            TodoStatus::Pending => "pending",
            TodoStatus::InProgress => "in_progress",
            TodoStatus::Completed => "completed",
            TodoStatus::Cancelled => "cancelled",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Todo {
    pub content: String,
    pub status: TodoStatus,
}
// Original TypeScript signature (returns Todo[]).
pub fn parseTodos(_value: String) {
    // if (!Array.isArray(value)) return []
    //   return value.flatMap((item) => {
    //     if (!isRecord(item) || typeof item.content !== "string" || !item.content) return []
    //     return [{ content: item.content, status: statuses.has(item.status) ? (item.status as TodoStatus) : "pending" }]
    //   })
}
pub fn todoMarker(_status: TodoStatus, _ascii___false: String) {
    // if (status === "completed") return ascii ? "[x]" : "[✓]"
    //   if (status === "in_progress") return ascii ? "[>]" : "[•]"
    //   if (status === "cancelled") return "[-]"
    //   return "[ ]"
}
// Original TypeScript signature (returns Todo[]).
pub fn sessionTodos(_messages: String /* ReadonlyArray<SessionMessageInfo> */, _boundary: String) {
    // const boundaryIndex = boundary ? messages.findIndex((message) => message.id === boundary) : -1
    //   const tool = messages
    //     .slice(0, boundaryIndex === -1 ? messages.length : boundaryIndex)
    //     .flatMap((message) => (message.type === "assistant" ? message.content : []))
    //     .findLast(
    //       (item): item is SessionMessageAssistantTool & { state: SessionMessageToolStateCompleted } =>
    //         item.type === "tool" && item.name === "todowrite" && item.state.status === "completed",
    //     )
    //   return parseTodos(tool?.state.input.todos)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const statuses = new Set<unknown>(["pending", "in_progress", "completed", "cancelled"])





/** The current list is the input of the latest completed `todowrite` call before the revert boundary. */"#;
