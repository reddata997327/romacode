//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/loop.ts`.
//!
// Original imports:
//   import { Effect, Stream } from "effect"
//   import { AIError, AssistantMessage, InvalidProviderOutputError, type LLMResponse, type TextResponse,
//            ResponseFold, Message, Usage, StreamEvent, ToolCallPart, type Finish, type FinishDetails,
//            type LLMRequest, type ToolInputError } from "./schema/index.js"
//   import type { DispatchResult, PendingCall } from "./tool-runtime.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// `Usage` projection: token counts and cost. `None` fields are undefined on
/// the wire.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Usage {
    pub context_tokens: Option<u64>,
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
    pub non_cached_input_tokens: Option<u64>,
    pub cache_read_input_tokens: Option<u64>,
    pub cache_write_input_tokens: Option<u64>,
    pub reasoning_tokens: Option<u64>,
    pub total_tokens: Option<u64>,
    /// Floating-point cost in the provider's currency unit.
    pub cost: Option<f64>,
}

/// The package error type (`AIError` from `schema/index.ts`); the loop raises
/// it for invalid provider output.
#[derive(Debug, Clone, PartialEq)]
pub struct AIError {
    /// Schema reason tag, e.g. `InvalidProviderOutput`.
    pub reason_tag: &'static str,
    pub message: String,
}

/// `ToolCallPart` projection: one model-issued tool call.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolCallPart {
    pub id: String,
    pub name: String,
    pub namespace: Option<String>,
    pub input: String,
    pub provider_executed: bool,
    pub provider_metadata: Option<String>,
}

/// `ToolInputError`: a call whose input was not valid JSON.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolInputError {
    pub id: String,
    pub name: String,
    pub namespace: Option<String>,
    pub raw: String,
}

/// `FinishDetails`: why and how a step ended.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FinishDetails {
    pub reason: FinishReason,
}

/// `FinishReason` literals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinishReason {
    Stop,
    Length,
    ContentFilter,
    ToolCalls,
    Error,
    Unknown,
}

/// `Message` projection: role plus serialized content parts.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Message {
    pub role: &'static str,
    pub content: Vec<ContentPart>,
}

/// One content part of any message.
#[derive(Debug, Clone, PartialEq)]
pub enum ContentPart {
    Text(String),
    ToolCall(ToolCallPart),
    ToolResult(ToolResultPart),
    Other,
}

/// `ToolResultPart` projection (as used by tool messages).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolResultPart {
    pub id: String,
    pub name: String,
    pub namespace: Option<String>,
    pub result: String,
    pub result_type: &'static str,
    pub provider_metadata: Option<String>,
}

/// `AssistantMessage`: role-fixed message with parts.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AssistantMessage {
    pub content: Vec<ContentPart>,
}

/// `Finish` stream event.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Finish {
    pub details: FinishDetails,
    pub message: Option<AssistantMessage>,
    pub usage: Option<Usage>,
    pub provider_metadata: Option<String>,
    /// The decoded structured answer when the stream was started with
    /// `schema` (`Finish & { readonly object: T }` in the original).
    pub object: Option<String>,
}

/// Stream event variants the loop inspects.
#[derive(Debug, Clone, PartialEq)]
pub enum StreamEvent {
    StepStart { index: usize },
    StepFinish { index: usize, usage: Option<Usage>, details: FinishDetails, provider_metadata: Option<String> },
    TextDelta { delta: String },
    ToolInputError { error: ToolInputError },
    ToolResult { id: String, name: String, namespace: Option<String>, result: String, provider_metadata: Option<String> },
    Finish(Finish),
    Other,
}

/// `LLMResponse` projection: one step's outcome.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LLMResponse {
    pub message: AssistantMessage,
    pub usage: Option<Usage>,
    pub finish: FinishDetails,
    pub tool_calls: Vec<ToolCallPart>,
    pub events: Vec<StreamEvent>,
}

/// `TextResponse` projection: a completed step.
pub type TextResponse = LLMResponse;

/// `LLMRequest` projection: model plus history and tool wiring.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LLMRequest {
    pub model: (String, String),
    pub messages: Vec<Message>,
    pub tool_choice: Option<ToolChoice>,
}

/// `ToolChoice`: mode or forced tool.
#[derive(Debug, Clone, PartialEq)]
pub enum ToolChoice {
    Auto { disable_parallel_tool_use: bool },
    None { disable_parallel_tool_use: bool },
    Required { disable_parallel_tool_use: bool },
    Tool { name: String, disable_parallel_tool_use: bool },
}

/// `PendingCall` from `tool-runtime.ts`: a call to answer before the next
/// step, with an optional pre-computed error.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PendingCall {
    pub call: ToolCallPart,
    pub error: Option<String>,
}

/// `DispatchResult` from `tool-runtime.ts`: the result of one dispatch.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DispatchResult {
    pub result: String,
    pub events: Vec<StreamEvent>,
}

/**
 * Client calls to answer before the next step. A call whose input was not
 * valid JSON carries the error the model gets back, so it can retry. A step
 * is final when it calls `answerTool`, even alongside other tools, or when it
 * hits the output token limit, which may have cut its calls off.
 */
pub fn pendingCalls(response: &LLMResponse, answer_tool: Option<&str>) -> Vec<PendingCall> {
    if response.finish.reason == FinishReason::Length {
        return Vec::new();
    }
    if let Some(answer_tool) = answer_tool {
        if response.tool_calls.iter().any(|call| call.name == answer_tool) {
            return Vec::new();
        }
    }
    let mut out: Vec<PendingCall> = response
        .tool_calls
        .iter()
        .filter(|call| !call.provider_executed)
        .map(|call| PendingCall { call: call.clone(), error: None })
        .collect();
    for event in &response.events {
        if let StreamEvent::ToolInputError { error } = event {
            out.push(PendingCall {
                call: invalidCall(error),
                error: Some(format!(
                    "Invalid tool arguments: the input is not valid JSON. Received: {}",
                    error.raw
                )),
            });
        }
    }
    out
}

/// The call to replay for input that was not valid JSON. Providers require an
/// object input, so it is empty.
fn invalidCall(event: &ToolInputError) -> ToolCallPart {
    ToolCallPart {
        id: event.id.clone(),
        name: event.name.clone(),
        namespace: event.namespace.clone(),
        input: "{}".to_string(),
        provider_executed: false,
        provider_metadata: None,
    }
}

/// Add the replayed calls for invalid input to the assistant message, so each
/// tool result has its call.
fn withInvalidCalls(message: &AssistantMessage, calls: &[ToolCallPart]) -> AssistantMessage {
    if calls.is_empty() {
        return message.clone();
    }
    let mut content = message.content.clone();
    content.extend(calls.iter().cloned().map(ContentPart::ToolCall));
    AssistantMessage { content }
}

/// The step's assistant message followed by one tool message per call, in
/// call order.
pub fn stepMessages(response: &LLMResponse, calls: &[PendingCall], results: &[DispatchResult]) -> Vec<Message> {
    let mut messages = Vec::new();
    let invalid: Vec<ToolCallPart> = calls
        .iter()
        .filter(|item| item.error.is_some())
        .map(|item| item.call.clone())
        .collect();
    messages.push(Message {
        role: "assistant",
        content: withInvalidCalls(&response.message, &invalid).content,
    });
    for (i, item) in calls.iter().enumerate() {
        let result = results.get(i).map(|r| r.result.clone()).unwrap_or_default();
        messages.push(Message {
            role: "tool",
            content: vec![ContentPart::ToolResult(ToolResultPart {
                id: item.call.id.clone(),
                name: item.call.name.clone(),
                namespace: item.call.namespace.clone(),
                result,
                result_type: "output",
                provider_metadata: item.call.provider_metadata.clone(),
            })],
        });
    }
    messages
}

/**
 * The request for the step after `response`, with its messages and tool
 * results appended. A caller's forced `toolChoice` applies to the first step
 * only; with `keepForcedChoice` (the answer tool's) it stays.
 */
pub fn nextRequest(
    request: &LLMRequest,
    response: &LLMResponse,
    calls: &[PendingCall],
    results: &[DispatchResult],
    keep_forced_choice: bool,
) -> LLMRequest {
    let mut next = request.clone();
    let keep = match &request.tool_choice {
        Some(ToolChoice::Required { .. }) | Some(ToolChoice::Tool { .. }) => !keep_forced_choice,
        _ => false,
    };
    if keep {
        let disable = match &request.tool_choice {
            Some(ToolChoice::Required { disable_parallel_tool_use }) => *disable_parallel_tool_use,
            Some(ToolChoice::Tool { disable_parallel_tool_use, .. }) => *disable_parallel_tool_use,
            _ => false,
        };
        next.tool_choice = Some(ToolChoice::Auto { disable_parallel_tool_use: disable });
    }
    next.messages.extend(stepMessages(response, calls, results));
    next
}

/// Sum usage across steps.
pub fn addUsage(total: Option<&Usage>, step: Option<&Usage>) -> Option<Usage> {
    match (total, step) {
        (None, other) => other.cloned(),
        (Some(other), None) => Some(other.clone()),
        (Some(total), Some(step)) => {
            let sum = |a: Option<u64>, b: Option<u64>| -> Option<u64> {
                if a.is_none() && b.is_none() {
                    None
                } else {
                    Some(a.unwrap_or(0).saturating_add(b.unwrap_or(0)))
                }
            };
            let sum_cost = |a: Option<f64>, b: Option<f64>| -> Option<f64> {
                if a.is_none() && b.is_none() {
                    None
                } else {
                    Some(a.unwrap_or(0.0) + b.unwrap_or(0.0))
                }
            };
            Some(Usage {
                // Context size describes the latest call, not a running total.
                context_tokens: step.context_tokens.or(total.context_tokens),
                input_tokens: sum(total.input_tokens, step.input_tokens),
                output_tokens: sum(total.output_tokens, step.output_tokens),
                non_cached_input_tokens: sum(total.non_cached_input_tokens, step.non_cached_input_tokens),
                cache_read_input_tokens: sum(total.cache_read_input_tokens, step.cache_read_input_tokens),
                cache_write_input_tokens: sum(total.cache_write_input_tokens, step.cache_write_input_tokens),
                reasoning_tokens: sum(total.reasoning_tokens, step.reasoning_tokens),
                total_tokens: sum(total.total_tokens, step.total_tokens),
                cost: sum_cost(total.cost, step.cost),
            })
        }
    }
}

/// The result of `collect`: every step of a stream from `stream` or `loop`,
/// folded into one value.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Collected {
    /// The final step's assistant message, the same one the terminal `finish`
    /// carries.
    pub message: AssistantMessage,
    /// One response per model call, in order.
    pub steps: Vec<TextResponse>,
    /// Each step's assistant message followed by its tool results, ready to
    /// append to the request's messages.
    pub messages: Vec<Message>,
    /// Usage from the terminal `finish`, summed across steps for a loop.
    pub usage: Option<Usage>,
    pub finish: FinishDetails,
    /// The decoded object when the stream was started with `schema`.
    pub object: Option<String>,
}

/// Internal fold state (`ResponseFold.empty()` stand-in).
#[derive(Debug, Clone, Default)]
struct FoldState {
    message: AssistantMessage,
    usage: Option<Usage>,
    details: FinishDetails,
    events: Vec<StreamEvent>,
    /// Finish payload of the step currently being folded.
    last_finish: Option<Finish>,
}

/// Run a stream from `stream` or `loop` to the end and fold its events into
/// the final result. The effect `Stream` becomes a plain iterator over
/// `StreamEvent`.
pub fn collect(events: impl IntoIterator<Item = StreamEvent>) -> Result<Collected, AIError> {
    let mut steps: Vec<TextResponse> = Vec::new();
    let mut messages: Vec<Message> = Vec::new();
    let mut step = FoldState::default();
    // Only `loop` emits step events. Between a `step-finish` and the next
    // `step-start`, tool results come from the loop running tools, and the
    // terminal `finish` follows a step that is already closed.
    let mut between_steps = false;
    // The last step's assistant message index, and its calls with invalid
    // input that the loop may answer.
    let mut assistant: isize = -1;
    let mut invalid: Vec<ToolCallPart> = Vec::new();
    let mut finish: Option<Finish> = None;

    let close = |step: &mut FoldState,
                 steps: &mut Vec<TextResponse>,
                 messages: &mut Vec<Message>,
                 assistant: &mut isize,
                 invalid: &mut Vec<ToolCallPart>,
                 details: FinishDetails,
                 usage: Option<Usage>| {
        steps.push(TextResponse {
            message: step.message.clone(),
            usage: usage.or(step.usage.clone()),
            finish: details.clone(),
            tool_calls: Vec::new(),
            events: Vec::new(),
        });
        messages.push(Message { role: "assistant", content: step.message.content.clone() });
        *assistant = (messages.len() - 1) as isize;
        *invalid = step
            .events
            .iter()
            .filter_map(|e| match e {
                StreamEvent::ToolInputError { error } => Some(invalidCall(error)),
                _ => None,
            })
            .collect();
        *step = FoldState::default();
    };

    for event in events {
        match event {
            StreamEvent::Finish(f) => {
                if !between_steps {
                    close(&mut step, &mut steps, &mut messages, &mut assistant, &mut invalid, f.details.clone(), f.usage.clone());
                }
                finish = Some(f);
            }
            StreamEvent::ToolResult { id, name, namespace, result, provider_metadata } if between_steps => {
                let call = invalid.iter().find(|item| item.id == id).cloned();
                let previous_index = assistant;
                if let (Some(call), Some(previous)) = (call, messages.get_mut(assistant.max(0) as usize)) {
                    if previous.role == "assistant" {
                        let old = previous.clone();
                        *previous = withInvalidCalls(
                            &AssistantMessage { content: old.content.clone() },
                            &[call],
                        )
                        .into_message();
                    }
                }
                messages.push(Message {
                    role: "tool",
                    content: vec![ContentPart::ToolResult(ToolResultPart {
                        id,
                        name,
                        namespace,
                        result,
                        result_type: "output",
                        provider_metadata,
                    })],
                });
            }
            other => {
                let is_step_finish = matches!(other, StreamEvent::StepFinish { .. });
                if matches!(other, StreamEvent::StepStart { .. }) {
                    between_steps = false;
                }
                reduce(&mut step, other);
                if !is_step_finish {
                    continue;
                }
                let (details, usage) = match step.last_finish.clone() {
                    Some(finish) => (finish.details, finish.usage),
                    None => (step.details.clone(), None),
                };
                close(&mut step, &mut steps, &mut messages, &mut assistant, &mut invalid, details, usage);
                between_steps = true;
            }
        }
    }

    let finish = finish.ok_or_else(|| AIError {
        reason_tag: "InvalidProviderOutput",
        message: "The stream ended without a finish event.".to_string(),
        timeout_ms: None,
    })?;
    // A `finish` always closes a step first. With `schema`, it carries the
    // final message with the answer tool's call turned into JSON text, so that
    // one replaces the folded message.
    if finish.message.is_some() {
        if let Some(message) = &finish.message {
            if assistant >= 0 {
                messages[assistant as usize] = Message { role: "assistant", content: message.content.clone() };
            }
            if let Some(last) = steps.last_mut() {
                last.message = message.clone();
            }
        }
    }
    let last = steps.len() - 1;
    let result = Collected {
        message: steps[last].message.clone(),
        steps,
        messages,
        usage: finish.usage.clone(),
        finish: finish.details.clone(),
        object: None,
    };
    Ok(result)
}

impl AssistantMessage {
    /// The port keeps `AssistantMessage` and `Message` separate; this bridges
    /// between them.
    fn into_message(self) -> Message {
        Message { role: "assistant", content: self.content }
    }
}

/// `ResponseFold.reduce` stand-in over the events the fold inspects.
fn reduce(state: &mut FoldState, event: StreamEvent) {
    match event {
        StreamEvent::TextDelta { delta } => {
            for part in state.message.content.iter_mut().rev() {
                if let ContentPart::Text(text) = part {
                    text.push_str(&delta);
                    return;
                }
            }
            state.message.content.push(ContentPart::Text(delta));
        }
        StreamEvent::ToolInputError { error } => state.events.push(StreamEvent::ToolInputError { error }),
        StreamEvent::StepFinish { index, usage, details, provider_metadata } => {
            let _ = index;
            state.usage = usage.clone();
            state.details = details.clone();
            let _ = provider_metadata;
            state.last_finish = Some(Finish {
                details,
                message: Some(state.message.clone()),
                usage,
                provider_metadata,
            });
            state.events.push(StreamEvent::Other);
        }
        StreamEvent::Other => state.events.push(StreamEvent::Other),
        StreamEvent::StepStart { index } => {
            let _ = index;
        }
        StreamEvent::ToolResult { .. } => state.events.push(StreamEvent::Other),
        StreamEvent::Finish(_) => {}
    }
}
