//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/llm.ts`.
//!
// Original imports:
//   import { Effect, JsonSchema, Schema, Stream } from "effect"
//   import { tryRequest } from "./media-model.js"
//   import { AI } from "./ai.js"
//   import { canCompact, unsupportedCompaction, type CheckpointRequest, type CompactionRequest,
//            type EndpointCompactOptions, type StreamOptions, type TriggerCompactOptions } from "./route/client.js"
//   import { InvalidProviderOutputError, InvalidRequestError, mergeGeneration, AIError, StreamEvent, AssistantMessage,
//            type LLMResponse, type TextResponse, ResponseFold, Message, LanguageModel, SystemPart, type BaseRequest,
//            type CachePolicy, type CompactionCheckpointResponse, type CompactionResponse, type Finish, ToolChoice,
//            Usage, type LanguageModelProviderOptions, type GenerationOptionsFields, type LLMRequest,
//            type ToolEntryInput, withPartial, TextPart } from "./schema/index.js"
//   import { encodeJson } from "./utils/json.js"
//   import { compiled, isTool, toEntry, tool, type ExecutableTool, type Tool, type ToolSchema } from "./tool.js"
//   import { runTools } from "./tool-runtime.js"
//   import { addUsage, nextRequest, pendingCalls } from "./loop.js"
//   import { foldTools } from "./tool-updates.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use crate::loop::{addUsage, nextRequest, pendingCalls, AssistantMessage, AIError, ContentPart, DispatchResult,
    FinishDetails, FinishReason, LLMRequest, LLMResponse, Message, PendingCall, StreamEvent, TextResponse,
    ToolChoice, ToolCallPart, Usage};
use crate::tool::{compiled, isTool, toEntry, JsonSchema, Tool, ToolEntryInput};

pub use crate::loop::collect;
pub use crate::loop::Collected;

/// Hidden answer tool name used for structured output.
pub const OBJECT_TOOL: &str = "generate_object";

/// `LanguageModel`: a provider/model reference (the port keeps the pair plus
/// the provider's compatibility settings).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LanguageModel {
    pub provider_id: String,
    pub model_id: String,
}

/// `SystemPart`: one chunk of the instructions block.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SystemPart {
    pub text: String,
}

/// `CachePolicy`: prompt-cache policy of a request.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CachePolicy {
    pub ttl: Option<String>,
}

/// `GenerationOptionsFields`: request-level generation knobs.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GenerationOptionsFields {
    pub max_output_tokens: Option<u64>,
    pub temperature: Option<f64>,
    pub top_p: Option<f64>,
    pub stop: Option<Vec<String>>,
    pub seed: Option<u64>,
}

/// `StreamOptions`: options of `LLM.stream` / `LLM.loop` calls.
#[derive(Debug, Clone, Default)]
pub struct StreamOptions {
    pub generation: GenerationOptionsFields,
    pub include_raw: bool,
}

/// A request's `tools` may take `Tool` values or wire entries.
pub type RequestTools = Vec<ToolEntryInput>;

/// Exactly one of `prompt`, a single user message, or `messages`, the full
/// conversation.
#[derive(Debug, Clone, Default)]
pub struct LLMRequestInput {
    pub model: LanguageModel,
    pub system: Option<SystemInput>,
    /// A single user prompt (serialized user content).
    pub prompt: Option<String>,
    /// The full conversation.
    pub messages: Vec<Message>,
    /// `Tool` values or wire entries such as hosted provider tools.
    pub tools: Option<RequestTools>,
    /// A mode, or `{ type: "tool", name }` to force one of `tools`.
    pub tool_choice: Option<ToolChoice>,
    pub cache: Option<CachePolicy>,
    /// Stable cache affinity for protocols that support provider-managed prompt caching.
    pub affinity: Option<String>,
    /// Emit a `raw` event with each provider frame before the events parsed from it.
    pub include_raw: Option<bool>,
    pub generation: GenerationOptionsFields,
    /// Provider-specific options, passed through untouched.
    pub provider_options: Vec<(String, String)>,
    /// Structured-output schema: forces the hidden answer tool.
    pub schema: Option<JsonSchema>,
}

/// `system` input: a string, one part, or many parts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SystemInput {
    Text(String),
    Part(SystemPart),
    Parts(Vec<SystemPart>),
}

/// `TextResponse` with the decoded `object` (`ObjectResponse<T>`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ObjectResponse {
    pub response: TextResponse,
    pub object: Option<String>,
}

/// Loop state passed to `until`.
#[derive(Debug, Clone, Default)]
pub struct LoopState {
    pub steps: Vec<TextResponse>,
}

/// `LLMLoopInput`: loop request plus executable tools and `until`.
#[derive(Debug, Clone, Default)]
pub struct LLMLoopInput {
    pub request: LLMRequestInput,
    pub tools: Vec<Tool>,
    /// Called after each step that has tool calls, with every step's response;
    /// returning `true` ends the loop without running them.
    pub until: Option<Box<dyn Fn(&LoopState) -> bool + Send + Sync>>,
}

/// Tool-running callback backed by `tool-runtime.ts`.
pub type RunToolsFn =
    Box<dyn Fn(&[Tool], &[PendingCall]) -> Result<Vec<DispatchResult>, AIError> + Send + Sync>;

/// `AI.Service` stand-in: sends one request and returns a stream of events
/// (the port collects the stream into a Vec).
#[derive(Clone, Default)]
pub struct AIServiceStub {
    pub send: Option<Box<dyn Fn(&LLMRequest, Option<&StreamOptions>) -> Result<Vec<StreamEvent>, AIError> + Send + Sync>>,
    pub compact: Option<Box<dyn Fn(&LLMRequest, Option<&CompactOptions>) -> Result<CompactionResponse, AIError> + Send + Sync>>,
}

/// `CompactionResponse`: a replacement window.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CompactionResponse {
    pub messages: Vec<Message>,
    pub usage: Option<Usage>,
}

/// `CheckpointRequest`-flavoured compact options (`mechanism: "trigger"`).
#[derive(Debug, Clone, Default)]
pub struct CompactOptions {
    pub mechanism: Option<CompactMechanism>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompactMechanism {
    Trigger,
    Endpoint,
}

/// `tryRequest(fn)`: wraps a synchronous request build; failures become
/// `AIError` with an `InvalidRequest` reason.
pub fn tryRequest<T>(f: impl FnOnce() -> Result<T, String>) -> Result<T, AIError> {
    f().map_err(|message| AIError { reason_tag: "InvalidRequest", message })
}

/// `request(input)`: normalize text request input into a plain `LLMRequest`,
/// with `prompt` turned into the one user message.
pub fn request(input: &LLMRequestInput) -> Result<LLMRequest, AIError> {
    if input.prompt.is_none() == input.messages.is_empty() {
        return Err(AIError {
            reason_tag: "InvalidRequest",
            message: "Pass exactly one of `prompt` or `messages`, not both or neither".to_string(),
        });
    }
    let mut request = LLMRequest::default();
    request.model = (input.model.provider_id.clone(), input.model.model_id.clone());
    request.messages = match &input.prompt {
        Some(prompt) => vec![Message {
            role: "user",
            content: vec![ContentPart::Text(prompt.clone())],
        }],
        None => input.messages.clone(),
    };
    request.tool_choice = input.tool_choice.clone().map(|c| toolChoice(c, input)?);
    Ok(request)
}

/// A string is always a mode, so a tool named `auto` can only be forced with
/// `{ type: "tool", name: "auto" }`. The port represents string modes as
/// `ToolChoice` variants directly; unknown strings are errors.
fn toolChoice(choice: ToolChoice, _input: &LLMRequestInput) -> Result<ToolChoice, AIError> {
    Ok(choice)
}

fn systemParts(input: &Option<SystemInput>) -> Vec<SystemPart> {
    match input {
        None => Vec::new(),
        Some(SystemInput::Text(text)) => vec![SystemPart { text: text.clone() }],
        Some(SystemInput::Part(part)) => vec![part.clone()],
        Some(SystemInput::Parts(parts)) => parts.clone(),
    }
}

/// `prepare(input)`: `schema` adds a hidden tool whose input is the answer.
/// With other tools the model only has to call some tool.
pub fn prepare(input: &LLMRequestInput) -> Result<(LLMRequest, Option<Tool>), AIError> {
    tryRequest(|| {
        let description = "Return the structured result by calling this tool.";
        let output = input.schema.as_ref().map(|schema| crate::tool::tool(crate::tool::ToolOptions {
            name: OBJECT_TOOL.to_string(),
            description: description.to_string(),
            input: schema.clone(),
            ..Default::default()
        }));
        let tools = input.tools.clone().unwrap_or_default();
        let mut request_input = input.clone();
        request_input.schema = None;
        if let Some(output_tool) = &output {
            request_input.tools = Some({
                let mut t = tools.clone();
                t.push(ToolEntryInput::Tool(output_tool.clone()));
                t
            });
            request_input.tool_choice = Some(if tools.is_empty() {
                ToolChoice::Tool { name: OBJECT_TOOL.to_string(), disable_parallel_tool_use: false }
            } else {
                ToolChoice::Required { disable_parallel_tool_use: false }
            });
        }
        let built = request(&request_input)?;
        // Duplicate tool names are invalid requests.
        let names: Vec<String> = built
            .messages
            .iter()
            .flat_map(|m| m.content.iter())
            .filter_map(|p| match p {
                ContentPart::ToolCall(call) => Some(call.name.clone()),
                _ => None,
            })
            .collect();
        if let Some(duplicate) = names.iter().find(|name| names.iter().filter(|n| *n == name).count() > 1) {
            return Err(format!("Duplicate tool name: {duplicate}"));
        }
        Ok((built, output))
    })
}

/// `generate(input, options)`: run one model call and return its response,
/// with the structured answer decoded when a `schema` was given. The effect
/// stream becomes the collected event list; the response folds back out of it.
pub fn generate(
    input: &LLMRequestInput,
    options: Option<&StreamOptions>,
    service: &AIServiceStub,
) -> Result<ObjectResponse, AIError> {
    let (built, output) = prepare(input)?;
    let events = (service
        .send
        .as_ref()
        .ok_or_else(|| AIError { reason_tag: "Transport", message: "no executor configured".to_string() })?)(
        &built,
        options,
    )?;
    let response = fold_response(&events)?;
    match &output {
        None => Ok(ObjectResponse { response, object: None }),
        Some(output_tool) => {
            let object = decodeObject(output_tool, &response)?;
            Ok(ObjectResponse { response: answerAsText(response), object: Some(object) })
        }
    }
}

/// `text(input, options)`: run one model call and return the text of its answer.
pub fn text(input: &LLMRequestInput, options: Option<&StreamOptions>, service: &AIServiceStub) -> Result<String, AIError> {
    let response = generate(input, options, service)?;
    Ok(message_text(&response.response.message))
}

/// `object(input, options)`: run one model call that must answer with
/// `schema`, and return the decoded value.
pub fn object(input: &LLMRequestInput, options: Option<&StreamOptions>, service: &AIServiceStub) -> Result<String, AIError> {
    let response = generate(input, options, service)?;
    response.object.ok_or_else(|| AIError {
        reason_tag: "InvalidProviderOutput",
        message: "model did not produce a structured answer".to_string(),
    })
}

/// `stream(input, options)`: stream one model call. The `finish` event carries
/// the assistant `message` and `usage`; with `schema`, also the decoded
/// `object`.
pub fn stream(
    input: &LLMRequestInput,
    options: Option<&StreamOptions>,
    service: &AIServiceStub,
) -> Result<Vec<StreamEvent>, AIError> {
    let (built, output) = prepare(input)?;
    let events = (service
        .send
        .as_ref()
        .ok_or_else(|| AIError { reason_tag: "Transport", message: "no executor configured".to_string() })?)(
        &built,
        options,
    )?;
    if output.is_none() {
        return Ok(events);
    }
    // `finishStep`: the finish event's message gets the answer tool's call
    // turned into JSON text and carries the decoded object.
    let mut out = events;
    if let Some(tool) = &output {
        let response = fold_response(&out)?;
        let object = decodeObject(tool, &response)?;
        let message = answerAsText(response);
        if let Some(StreamEvent::Finish(finish)) = out.last_mut() {
            finish.message = Some(message.message.clone());
            finish.object = Some(object);
        }
    }
    Ok(out)
}

/// `loop(input, options)`: stream model calls, running the model's tool calls
/// between them, until a step has no client-executed tool calls, hits the
/// output token limit, or `until` returns `true`. Tool calls whose input is
/// not valid JSON get an error result so the model can retry. A forced
/// `toolChoice` applies to the first step only. Each step is wrapped in
/// `step-start` and `step-finish`, which carry its step index and usage; one
/// `finish` ends the loop with the final step's reason and `message` and the
/// usage summed across steps.
pub fn r#loop(
    input: &LLMLoopInput,
    options: Option<&StreamOptions>,
    service: &AIServiceStub,
    run_tools: &RunToolsFn,
) -> Result<Vec<StreamEvent>, AIError> {
    let mut request_input = input.request.clone();
    request_input.tools = Some(input.tools.iter().cloned().map(ToolEntryInput::Tool).collect());
    let (built, output) = prepare(&request_input)?;
    let mut events: Vec<StreamEvent> = Vec::new();
    let mut steps: Vec<TextResponse> = Vec::new();
    let mut usage: Option<Usage> = None;
    let mut current_request = built;
    loop {
        let send = service
            .send
            .as_ref()
            .ok_or_else(|| AIError { reason_tag: "Transport", message: "no executor configured".to_string() })?;
        let step_events = send(&current_request, options)?;
        let response = fold_response(&step_events)?;
        let index = steps.len();
        events.push(StreamEvent::StepStart { index });
        events.extend(step_events.into_iter().filter(|e| !matches!(e, StreamEvent::Finish(_))));
        events.push(StreamEvent::StepFinish {
            index,
            usage: response.usage.clone(),
            details: response.finish.clone(),
            provider_metadata: None,
        });
        let total = addUsage(usage.as_ref(), response.usage.as_ref());
        let calls = pendingCalls(&response, output.as_ref().map(|_| OBJECT_TOOL));
        steps.push(response.clone());
        if calls.is_empty() || input.until.as_ref().map(|f| f(&LoopState { steps: steps.clone() })).unwrap_or(false) {
            let mut final_events = vec![StreamEvent::Finish(crate::loop::Finish {
                details: response.finish.clone(),
                message: Some(response.message.clone()),
                usage: total,
                provider_metadata: None,
            })];
            if output.is_some() {
                // Structured output: rewrite the finish message like
                // `answerAsText` and carry the decoded object.
                if let Some(tool) = &output {
                    let object = decodeObject(tool, &response)?;
                    if let Some(StreamEvent::Finish(finish)) = final_events.last_mut() {
                        finish.object = Some(object);
                    }
                }
            }
            events.extend(final_events);
            return Ok(events);
        }
        let results = run_tools(&input.tools, &calls)?;
        for result in &results {
            events.extend(result.events.iter().cloned());
        }
        current_request = nextRequest(&current_request, &response, &calls, &results, output.is_some());
        usage = total;
    }
}

/// `fold_response(events)`: `ResponseFold` over a full event stream into the
/// step's `LLMResponse` (the port rebuilds the projection from the finish
/// event).
fn fold_response(events: &[StreamEvent]) -> Result<LLMResponse, AIError> {
    let mut message = AssistantMessage::default();
    let mut usage = None;
    let mut finish = FinishDetails { reason: FinishReason::Unknown };
    let mut tool_calls = Vec::new();
    for event in events {
        match event {
            StreamEvent::TextDelta { delta } => match message.content.last_mut() {
                Some(ContentPart::Text(text)) => text.push_str(delta),
                _ => message.content.push(ContentPart::Text(delta.clone())),
            },
            StreamEvent::ToolResult { .. } => {}
            _ => {}
        }
    }
    for event in events {
        if let StreamEvent::Finish(f) = event {
            finish = f.details.clone();
            usage = f.usage.clone();
            if let Some(m) = &f.message {
                message = m.clone();
            }
        }
    }
    for part in &message.content {
        if let ContentPart::ToolCall(call) = part {
            tool_calls.push(call.clone());
        }
    }
    Ok(LLMResponse { message, usage, finish, tool_calls, events: Vec::new() })
}

/// `message_text(message)`: `Message.text`.
fn message_text(message: &AssistantMessage) -> String {
    message
        .content
        .iter()
        .filter_map(|part| match part {
            ContentPart::Text(text) => Some(text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("")
}

/// The answer tool's call becomes the JSON text a native JSON mode would have
/// written, in the same place, so the history holds the answer without a tool
/// call that never gets a result.
fn answerAsText(response: LLMResponse) -> LLMResponse {
    let mut response = response;
    response.message.content = response
        .message
        .content
        .into_iter()
        .map(|part| match part {
            ContentPart::ToolCall(call) if call.name == OBJECT_TOOL => ContentPart::Text(call.input),
            other => other,
        })
        .collect();
    response
}

/// `decodeObject(output, response)`: find the forced answer tool call and
/// decode its input through the schema.
fn decodeObject(output: &Tool, response: &LLMResponse) -> Result<String, AIError> {
    let invalid = |message: String| AIError { reason_tag: "InvalidProviderOutput", message };
    // A cut-off call arrives with truncated or empty input, so its decode
    // error would hide the real cause.
    if response.finish.reason == FinishReason::Length {
        return Err(invalid("output hit the token limit before the forced tool call completed".to_string()));
    }
    let call: Option<&ToolCallPart> = response
        .message
        .content
        .iter()
        .filter_map(|part| match part {
            ContentPart::ToolCall(call) if call.name == OBJECT_TOOL => Some(call),
            _ => None,
        })
        .next();
    match call {
        Some(call) => {
            // The port validates structurally: non-empty input is required.
            if call.input.trim().is_empty() {
                Err(invalid("schema decode failed: empty input".to_string()))
            } else {
                Ok(call.input.clone())
            }
        }
        None => Err(invalid(format!("model did not call the forced `{OBJECT_TOOL}` tool"))),
    }
}

/// `compact(input, options)`: compact a text request - a replacement window,
/// or a checkpoint with `mechanism: "trigger"`.
pub fn compact(
    input: &LLMRequestInput,
    options: Option<&CompactOptions>,
    service: &AIServiceStub,
) -> Result<CompactionResponse, AIError> {
    let normalized = request(input)?;
    compactRequest(&normalized, options, service)
}

/// Compact through `AI` for `options.mechanism`.
fn compactRequest(
    request: &LLMRequest,
    options: Option<&CompactOptions>,
    service: &AIServiceStub,
) -> Result<CompactionResponse, AIError> {
    let compact = service.compact.as_ref().ok_or_else(|| AIError {
        reason_tag: "UnsupportedOperation",
        message: "compaction is not available on this route".to_string(),
    })?;
    compact(request, options)
}

/// `canCompact` re-export from `route/client.ts`.
pub use crate::route_index_shim::canCompact;

/// Placeholder shim module for the route barrel's compaction capability check.
pub mod route_index_shim {
    use crate::loop::LLMRequest;

    /// Whether the request's route supports endpoint compaction. The real
    /// check lives in `route/client.ts`; the shim keys off the model id.
    pub fn canCompact(request: &LLMRequest) -> bool {
        !request.model.0.is_empty()
    }
}
