//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/tool-history.ts`.
//!
// Original imports:
//   import { type Message, ToolMessage, ToolResultPart, type ToolCallPart } from "./schema/messages.js"

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use std::collections::HashMap;

pub const EMPTY_TOOL_OUTPUT: &str = "(no tool output)";
pub const MISSING_TOOL_RESULT: &str = "Tool result missing";

/// `ToolCallPart` projection: a model-issued call awaiting results.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolCallPart {
    pub id: String,
    pub name: String,
    pub namespace: Option<String>,
    pub provider_executed: bool,
}

/// Result value of a tool call (`{ type: "text" | "error" | "content", value }`).
#[derive(Debug, Clone, PartialEq)]
pub enum ToolResultValue {
    Text(String),
    Error(String),
    Content(Vec<ContentItem>),
}

/// One item of a content-valued tool result.
#[derive(Debug, Clone, PartialEq)]
pub enum ContentItem {
    Text(String),
    Media { media_type: String, data: String },
}

impl ContentItem {
    fn is_blank_text(&self) -> bool {
        matches!(self, ContentItem::Text(t) if t.is_empty())
    }
}

/// `ToolResultPart` projection.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolResultPart {
    pub id: String,
    pub name: String,
    pub namespace: Option<String>,
    pub result: ToolResultValue,
    /// `"output"` when successful, `"error"` when the tool failed.
    pub result_type: &'static str,
    pub provider_executed: bool,
}

/// Message roles used by the LLM history.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    System,
    User,
    Assistant,
    Tool,
}

/// `Message` projection with the parts the normalizer inspects.
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    System { tools_changes: Option<ToolChanges> },
    User,
    Assistant { content: Vec<AssistantPart> },
    Tool { content: Vec<ToolResultPart> },
}

/// Parts of an assistant message.
#[derive(Debug, Clone, PartialEq)]
pub enum AssistantPart {
    Text(String),
    ToolCall(ToolCallPart),
    Other,
}

/// `Message.tools` changes carried by a system update.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolChanges {
    pub add: Vec<()>,
    pub remove: Vec<String>,
}

impl Message {
    fn role(&self) -> Role {
        match self {
            Message::System { .. } => Role::System,
            Message::User => Role::User,
            Message::Assistant { .. } => Role::Assistant,
            Message::Tool { .. } => Role::Tool,
        }
    }
}

/// `normalizeToolHistory(messages)`: repair a tool-call/tool-result history so
/// providers accept it. Every pending client-executed tool call must have a
/// matching result; missing results get a synthetic error result; empty results
/// become `"(no tool output)"`; system updates wait until every pending call
/// is answered.
pub fn normalizeToolHistory(messages: &[Message]) -> Vec<Message> {
    let mut normalized: Vec<Message> = Vec::new();
    let mut pending: HashMap<String, ToolCallPart> = HashMap::new();
    // System updates cannot sit between a tool call and its results, so they wait until every pending call is answered.
    let mut held: Vec<Message> = Vec::new();

    fn releaseHeld(pending: &HashMap<String, ToolCallPart>, normalized: &mut Vec<Message>, held: &mut Vec<Message>) {
        if !pending.is_empty() {
            return;
        }
        normalized.append(held);
    }

    fn appendMissingResults(
        pending: &mut HashMap<String, ToolCallPart>,
        normalized: &mut Vec<Message>,
        held: &mut Vec<Message>,
    ) {
        if !pending.is_empty() {
            let calls: Vec<ToolCallPart> = pending.values().cloned().collect();
            normalized.push(missingToolResults(&calls));
        }
        pending.clear();
        releaseHeld(pending, normalized, held);
    }

    for message in messages.iter().cloned() {
        if message.role() == Role::User || message.role() == Role::Assistant {
            appendMissingResults(&mut pending, &mut normalized, &mut held);
        }

        if let Message::Tool { content } = &message {
            if let Some(tool) = normalizeToolMessage(content, &mut pending) {
                normalized.push(tool);
            }
            releaseHeld(&pending, &mut normalized, &mut held);
            continue;
        }

        if message.role() == Role::System && !pending.is_empty() {
            held.push(message);
            continue;
        }

        let is_assistant = message.role() == Role::Assistant;
        if let Message::Assistant { content } = &message {
            for part in content {
                if let AssistantPart::ToolCall(call) = part {
                    if !call.provider_executed {
                        pending.insert(call.id.clone(), call.clone());
                    }
                }
            }
        }
        normalized.push(message);
        let _ = is_assistant;
    }
    appendMissingResults(&mut pending, &mut normalized, &mut held);

    normalized
}

/// A `tool` message whose every result is dropped becomes `None` (the original
/// returns `undefined` and the caller skips it).
fn missingToolResults(calls: &[ToolCallPart]) -> Message {
    Message::Tool {
        content: calls
            .iter()
            .map(|call| ToolResultPart {
                id: call.id.clone(),
                name: call.name.clone(),
                namespace: call.namespace.clone(),
                result: ToolResultValue::Error(MISSING_TOOL_RESULT.to_string()),
                result_type: "error",
                provider_executed: false,
            })
            .collect(),
    }
}

fn normalizeToolMessage(content: &[ToolResultPart], pending: &mut HashMap<String, ToolCallPart>) -> Option<Message> {
    let mut mapped: Vec<ToolResultPart> = Vec::with_capacity(content.len());
    for part in content {
        // `part.type !== "tool-result"` cannot happen here (every part is a
        // tool result), so only provider-executed results pass through as-is.
        if part.provider_executed {
            mapped.push(part.clone());
            continue;
        }
        let call = pending.remove(&part.id);
        mapped.push(normalizeToolResult(part, call));
    }
    if mapped.is_empty() {
        return None;
    }
    Some(Message::Tool { content: mapped })
}

fn normalizeToolResult(part: &ToolResultPart, call: Option<ToolCallPart>) -> ToolResultPart {
    let mut named = part.clone();
    if let Some(call) = call {
        if named.name != call.name || named.namespace != call.namespace {
            named.name = call.name;
            named.namespace = call.namespace.clone();
        }
    }
    match &named.result {
        ToolResultValue::Text(value) if value.is_empty() => {
            named.result = ToolResultValue::Text(EMPTY_TOOL_OUTPUT.to_string());
        }
        ToolResultValue::Error(value) if value.is_empty() => {
            named.result = ToolResultValue::Error(EMPTY_TOOL_OUTPUT.to_string());
        }
        ToolResultValue::Content(items) => {
            let value: Vec<ContentItem> = items.iter().filter(|item| !item.is_blank_text()).cloned().collect();
            if value.is_empty() {
                named.result = ToolResultValue::Text(EMPTY_TOOL_OUTPUT.to_string());
            } else if value.len() != items.len() {
                named.result = ToolResultValue::Content(value);
            }
        }
        _ => {}
    }
    named
}
