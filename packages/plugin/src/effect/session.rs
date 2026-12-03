//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/effect/session.ts`.
//!
// Original imports:
//   import type { ExperimentalSessionApi, SessionApi } from "@romacode/client/effect/api"
//   import type { GenerationOptionsFields, Message, SystemPart } from "@romacode/ai/effect"
//   import type { Agent } from "@romacode/schema/agent"
//   import type { Model } from "@romacode/schema/model"
//   import type { PromptInput } from "@romacode/schema/prompt-input"
//   import type { Session } from "@romacode/schema/session"
//   import type { SessionInbox } from "@romacode/schema/session-inbox"
//   import type { SessionError } from "@romacode/schema/session-error"
//   import type { SessionMessage } from "@romacode/schema/session-message"
//   import type { TokenUsage } from "@romacode/schema/token-usage"
//   import type { JsonSchema, Types } from "effect"
//   import type { ModelHooks } from "./registration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Strong ids, mirroring the schema namespaces.
pub type SessionID = String;
pub type SessionMessageID = String;
pub type AgentID = String;

/// `Model.Ref`: provider and model ids selecting a model.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModelRef {
    pub providerID: String,
    pub modelID: String,
}

/// `SessionInbox.Delivery`: how an input reaches a running session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    Steer,
    Queue,
}

/// A prompt as submitted by a user or caller (`PromptInput.Prompt`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PromptInputPrompt {
    pub text: String,
    pub files: Vec<String>,
    pub agents: Vec<String>,
    pub skills: Vec<String>,
}

/// `SessionPrompt` hook payload.
#[derive(Debug, Clone, Default)]
pub struct SessionPrompt {
    pub sessionID: SessionID,
    pub messageID: SessionMessageID,
    pub prompt: PromptInputPrompt,
    pub metadata: Option<Vec<(String, String)>>,
    pub delivery: Option<Delivery>,
}

/// Request overrides. Typed keys are generation settings; any other key is a
/// provider option.
pub type SessionRequestOptions = Vec<(String, String)>;

/// A request message. `metadata` is the stored Session message's metadata, for
/// reading only; it is not sent to the model.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionRequestMessage {
    /// Role: `user`, `assistant`, `system`, `tool`.
    pub role: String,
    /// Text content when the part is text.
    pub text: Option<String>,
    /// Tool invocation name when the part is a tool call.
    pub tool_call_id: Option<String>,
    pub metadata: Option<Vec<(String, String)>>,
}

/// A system part: one chunk of the instructions block. Each source keeps its
/// text in `metadata.experimental.instructions` as `{ key, text }`; it is not
/// updated when a hook edits `text`. Experimental.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SystemPart {
    pub key: String,
    pub text: String,
}

/// `SessionRequest` hook payload: everything about the model call about to run.
#[derive(Debug, Clone, Default)]
pub struct SessionRequest {
    pub sessionID: SessionID,
    pub model: ModelRef,
    pub system: Vec<SystemPart>,
    pub messages: Vec<SessionRequestMessage>,
    pub options: SessionRequestOptions,
}

/// Tools offered to the model: JSON schema keyed by tool name.
pub type Tools = Vec<(String, (String, String))>; // name -> (description, json schema text)

/// `SessionContext` extends a request with the agent and tool set.
#[derive(Debug, Clone, Default)]
pub struct SessionContext {
    pub sessionID: SessionID,
    pub model: ModelRef,
    pub system: Vec<SystemPart>,
    pub messages: Vec<SessionRequestMessage>,
    pub options: SessionRequestOptions,
    pub agent: AgentID,
    pub tools: Tools,
}

/// `SessionCompactionResult`: a hook-provided summary replaces the model call.
#[derive(Debug, Clone, Default)]
pub struct SessionCompactionResult {
    pub summary: String,
    /// `native.messages`, when set, must be a provider replacement window; it
    /// replays instead of `summary`.
    pub native_messages: Option<Vec<SessionRequestMessage>>,
    pub metadata: Option<Vec<(String, String)>>,
    /// Token usage of the summarized window (`TokenUsage.Info`).
    pub tokens: Option<TokenUsageInfo>,
}

/// `TokenUsage.Info` projection.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TokenUsageInfo {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write: u64,
}

/// `SessionCompaction` hook payload.
#[derive(Debug, Clone, Default)]
pub struct SessionCompaction {
    pub context: SessionContext,
    /// Set to use this compaction and skip the model request.
    pub result: Option<SessionCompactionResult>,
}

/// `SessionGenerate` hook payload (same shape as the context).
pub type SessionGenerate = SessionContext;

/// `SessionTitle` hook payload.
#[derive(Debug, Clone, Default)]
pub struct SessionTitle {
    pub request: SessionRequest,
    /// Set to use this title and skip the model request.
    pub result: Option<String>,
}

/// Why a Session request is being made. Auxiliary requests share the Session's
/// hook identity but need to be told apart from the agent loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionRequestKind {
    Primary,
    Compaction,
    Title,
    Generate,
}

/// `experimental.model.resolve`: runs whenever a Session resolves the model for
/// a request, before anything is built for it. `model` starts as the Session's
/// or agent's selection; change it to serve this request with another model
/// from the same provider, including models hidden from the picker. The
/// Session keeps its selection, and the request and its records use the new
/// model. Router models such as GitHub Copilot's Auto use it. Experimental.
#[derive(Debug, Clone, Default)]
pub struct SessionModelResolve {
    pub sessionID: SessionID,
    pub agent: AgentID,
    pub kind: SessionRequestKind,
    pub model: ModelRef,
}

/// `model.request`: final request shape, with optional baseURL override.
#[derive(Debug, Clone, Default)]
pub struct SessionModelRequest {
    pub sessionID: SessionID,
    pub agent: AgentID,
    pub model: ModelRef,
    pub kind: SessionRequestKind,
    pub baseURL: Option<String>,
    pub headers: Vec<(String, String)>,
}

/// An HTTP request/response pair as plain data (`Request` / `Response` in the
/// original become method + url + headers + body text).
#[derive(Debug, Clone, Default)]
pub struct HttpExchange {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

/// `http.request` hook payload; `response` is set on the response phase.
#[derive(Debug, Clone, Default)]
pub struct SessionHttpRequest {
    pub sessionID: SessionID,
    pub agent: AgentID,
    pub model: ModelRef,
    pub kind: SessionRequestKind,
    pub request: HttpExchange,
    pub response: Option<HttpExchange>,
}

/// `http.response` hook payload.
#[derive(Debug, Clone, Default)]
pub struct SessionHttpResponse {
    pub sessionID: SessionID,
    pub agent: AgentID,
    pub model: ModelRef,
    pub kind: SessionRequestKind,
    pub request: HttpExchange,
    pub response: HttpExchange,
}

/// `experimental.ws.handshake`: connection a WebSocket-backed request opens or
/// reuses. Runs once per model call before the Session's socket is selected;
/// changing `url` or `headers` reopens the socket. Experimental.
#[derive(Debug, Clone, Default)]
pub struct SessionWebSocketHandshake {
    pub sessionID: SessionID,
    pub agent: AgentID,
    pub model: ModelRef,
    pub kind: SessionRequestKind,
    pub url: String,
    pub headers: Vec<(String, String)>,
}

/// `experimental.ws.send`: outbound frame about to be written to the Session's
/// socket, after the provider driver has built it. Replacing `frame` sends the
/// replacement verbatim; the driver still tracks state from the provider's
/// replies, so a rewrite that changes protocol meaning is on the plugin.
/// Experimental.
#[derive(Debug, Clone, Default)]
pub struct SessionWebSocketSend {
    pub sessionID: SessionID,
    pub agent: AgentID,
    pub model: ModelRef,
    pub kind: SessionRequestKind,
    pub frame: String,
}

/// `experimental.ws.receive`: inbound frame read from the Session's socket,
/// before the provider driver observes it. Replacing `frame` hands the
/// replacement to the driver verbatim. Experimental.
#[derive(Debug, Clone, Default)]
pub struct SessionWebSocketReceive {
    pub sessionID: SessionID,
    pub agent: AgentID,
    pub model: ModelRef,
    pub kind: SessionRequestKind,
    pub frame: String,
}

/// `SessionRetryDecision`: `{ retry: false } | { retry: true; delay: number }`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionRetryDecision {
    NoRetry,
    Retry { delay_millis: u64 },
}

/// `SessionError.Error` projection: a provider-side failure with its kind.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SessionErrorInfo {
    pub kind: String,
    pub message: String,
    pub retryable: bool,
}

/// `retry` hook payload.
#[derive(Debug, Clone, Default)]
pub struct SessionRetry {
    pub sessionID: SessionID,
    pub agent: AgentID,
    pub model: ModelRef,
    pub error: SessionErrorInfo,
    pub attempt: u32,
    pub decision: Option<SessionRetryDecision>,
}

/// Background work still running for the idle Session or one of its
/// descendants. `sessionID` is the Session that owns the job: the idle Session
/// itself, or a descendant such as a subagent child.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionIdleBackground {
    Codemode { sessionID: SessionID, jobID: String },
    Shell { sessionID: SessionID, shellID: String, command: String },
    Subagent { sessionID: SessionID, childSessionID: SessionID, agent: String, description: String },
    Image { sessionID: SessionID, path: String, model: String },
    Video { sessionID: SessionID, path: String },
}

/// `experimental.idle`: runs when a Session finishes model work and has no
/// pending input, just before it goes idle. It does not run after
/// interruption, failure, or control-only work such as a manual compaction.
/// Input admitted by the hook, such as a synthetic message, runs in the same
/// execution instead of the Session going idle.
///
/// `background` lists work that is still running. When the Session's own shell
/// or subagent finishes, its notice wakes the Session and the hook runs again,
/// so a plugin that waits for that work can simply return. Work a descendant
/// owns, such as a shell a subagent left running, wakes that descendant
/// instead, so it is listed for information only. Notices admitted with
/// `resume: false`, such as those recovered after a restart, wait for the next
/// wake. Experimental.
#[derive(Debug, Clone, Default)]
pub struct SessionIdle {
    pub sessionID: SessionID,
    pub background: Vec<SessionIdleBackground>,
}

/// Hook event list (`SessionHooks`): each variant carries the payload of one
/// session hook point.
#[derive(Debug, Clone)]
pub enum SessionHook {
    Fork { sessionID: SessionID },
    Prompt(SessionPrompt),
    Context(SessionContext),
    Compaction(SessionCompaction),
    Generate(SessionGenerate),
    Title(SessionTitle),
    ExperimentalModelResolve(SessionModelResolve),
    ModelRequest(SessionModelRequest),
    HttpRequest(SessionHttpRequest),
    HttpResponse(SessionHttpResponse),
    ExperimentalWsHandshake(SessionWebSocketHandshake),
    ExperimentalWsSend(SessionWebSocketSend),
    ExperimentalWsReceive(SessionWebSocketReceive),
    Retry(SessionRetry),
    ExperimentalIdle(SessionIdle),
}

/// Hook name as used by the wire/registration surface.
pub fn hook_name(hook: &SessionHook) -> &'static str {
    match hook {
        SessionHook::Fork { .. } => "fork",
        SessionHook::Prompt(_) => "prompt",
        SessionHook::Context(_) => "context",
        SessionHook::Compaction(_) => "compaction",
        SessionHook::Generate(_) => "generate",
        SessionHook::Title(_) => "title",
        SessionHook::ExperimentalModelResolve(_) => "experimental.model.resolve",
        SessionHook::ModelRequest(_) => "model.request",
        SessionHook::HttpRequest(_) => "http.request",
        SessionHook::HttpResponse(_) => "http.response",
        SessionHook::ExperimentalWsHandshake(_) => "experimental.ws.handshake",
        SessionHook::ExperimentalWsSend(_) => "experimental.ws.send",
        SessionHook::ExperimentalWsReceive(_) => "experimental.ws.receive",
        SessionHook::Retry(_) => "retry",
        SessionHook::ExperimentalIdle(_) => "experimental.idle",
    }
}

/// `ModelHooks<SessionHooks>`: register callbacks per hook name.
#[derive(Default, Clone)]
pub struct SessionHooks {
    pub handlers: Vec<(&'static str, std::sync::Arc<dyn Fn(&SessionHook) + Send + Sync>)>,
}

impl SessionHooks {
    pub fn hook(&mut self, name: &'static str, f: std::sync::Arc<dyn Fn(&SessionHook) + Send + Sync>) {
        self.handlers.push((name, f));
    }
}

/// The session domain capability: the client session API surface a plugin can
/// call, plus the hook registry. The listed operations mirror
/// `Pick<SessionApi, ...> & Pick<ExperimentalSessionApi, "wait" | "instructions">`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionOperation {
    List,
    Create,
    Get,
    Remove,
    SwitchAgent,
    SwitchModel,
    Prompt,
    Generate,
    Command,
    Compact,
    Synthetic,
    Interrupt,
    Update,
    Move,
    Context,
    Wait,
    Instructions,
}

pub static SESSION_DOMAIN_OPERATIONS: &[SessionOperation] = &[
    SessionOperation::List,
    SessionOperation::Create,
    SessionOperation::Get,
    SessionOperation::Remove,
    SessionOperation::SwitchAgent,
    SessionOperation::SwitchModel,
    SessionOperation::Prompt,
    SessionOperation::Generate,
    SessionOperation::Command,
    SessionOperation::Compact,
    SessionOperation::Synthetic,
    SessionOperation::Interrupt,
    SessionOperation::Update,
    SessionOperation::Move,
    SessionOperation::Context,
    SessionOperation::Wait,
    SessionOperation::Instructions,
];
