//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/session-message.ts`.
//!
//! Original imports:
//!   export * as SessionMessage from "./session-message.js"
//!   import { Schema } from "effect"
//!   import { optional } from "./schema.js"
//!   import { Content } from "./tool.js"
//!   import { Location } from "./location.js"
//!   import { Model } from "./model.js"
//!   import { Project } from "./project.js"
//!   import { Attachment, Prompt } from "./prompt.js"
//!   import { DateTimeUtcFromMillis, PositiveInt, RelativePath, statics } from "./schema.js"
//!   import { ascending } from "./identifier.js"
//!   import { Shell as ShellSchema } from "./shell.js"
//!   import { FinishReason } from "./llm.js"
//!   import { SessionError } from "./session-error.js"
//!   import { Agent } from "./agent.js"
//!   import { Skill as SkillSchema } from "./skill.js"
//!   import { Money } from "./money.js"
//!   import { Snapshot } from "./snapshot.js"
//!   import { TokenUsage } from "./token-usage.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// ---------------------------------------------------------------------------
// ID
// ---------------------------------------------------------------------------

/// `SessionMessage.ID` - a string starting with `msg_`.
pub type ID = String;

/// `ID.create` static: `msg_` + ascending timestamp identifier.
pub fn id_create() -> ID {
    format!("msg_{}", ascending())
}

/// `ID.fromEvent` static: rewrite an `evt_` id to `msg_`.
pub fn id_from_event(event_id: &str) -> ID {
    event_id.replacen("evt_", "msg_", 1)
}

/// Timestamp identifier from `./identifier.js` (ascending variant), inlined
/// for self-containment.
fn ascending() -> String {
    use std::sync::Mutex;
    use std::time::{SystemTime, UNIX_EPOCH};
    static STATE: Mutex<(i64, u64)> = Mutex::new((0, 0));
    const CHARS: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let mut state = STATE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if timestamp != state.0 {
        state.0 = timestamp;
        state.1 = 0;
    }
    state.1 += 1;
    let value: i128 = (timestamp as i128) * 0x1000 + (state.1 as i128);
    let mut out = String::with_capacity(26);
    for index in 0..6 {
        let byte = ((value >> (40 - 8 * index)) & 0xff) as u8;
        out.push_str(&format!("{:02x}", byte));
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as u64)
        .unwrap_or(0);
    let mut seed = nanos ^ (timestamp as u64).rotate_left(17);
    for _ in 0..14 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        out.push(CHARS[((seed & 0xff) % 62) as usize] as char);
    }
    out
}

// ---------------------------------------------------------------------------
// Shared base and scalar types
// ---------------------------------------------------------------------------

/// Opaque JSON value for record-shaped fields.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum JsonValue {
    #[default]
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

/// Base fields shared by most message variants.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Base {
    pub id: ID,
    pub metadata: Option<Vec<(String, JsonValue)>>,
    /// Milliseconds since the Unix epoch (`DateTimeUtcFromMillis`).
    pub time_created: f64,
}

/// Provider-owned replay data, keyed by the producing provider's metadata
/// fields and echoed back verbatim. A tool's result data is merged into its
/// call data, so adapters must not reuse a key with a different value across
/// the two.
pub type Native = Vec<(String, JsonValue)>;

/// `Model.Ref` (from `./model.js`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelRef {
    pub id: String,
    pub providerID: String,
    pub variant: Option<String>,
}

/// `Location.Ref` (from `./location.js`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LocationRef {
    pub directory: String,
    pub workspaceID: Option<String>,
}

/// `Money.USD`.
pub type Money = f64;

/// `TokenUsage.Info` (from `./token-usage.js`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TokenUsageInfo {
    pub input: f64,
    pub output: f64,
    pub reasoning: f64,
    pub cache_read: f64,
    pub cache_write: f64,
}

/// `Snapshot.ID` (from `./snapshot.js`).
pub type SnapshotID = String;

/// `FinishReason` (from `./llm.js`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FinishReason {
    #[default]
    Stop,
    Length,
    ToolCalls,
    ContentFilter,
    Error,
    Unknown,
}

impl FinishReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            FinishReason::Stop => "stop",
            FinishReason::Length => "length",
            FinishReason::ToolCalls => "tool-calls",
            FinishReason::ContentFilter => "content-filter",
            FinishReason::Error => "error",
            FinishReason::Unknown => "unknown",
        }
    }
}

/// `Session.StructuredError` (from `./session-error.js`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionError {
    pub r#type: String,
    pub message: String,
    /// HTTP status in `[100, 599]`.
    pub status: Option<i32>,
    pub response_body: Option<String>,
    /// How long the provider asked to wait before trying again, counted from
    /// when the failure was recorded.
    pub retryAfterMs: Option<u32>,
}

/// Prompt attachment shapes (from `./prompt.js`), kept light.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileAttachment {
    /// Base64-encoded bytes, or a `media:` hash URI for server-held files.
    pub data: String,
    pub mime: String,
    /// "inline" or "uri".
    pub source_uri: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
}

/// `AgentAttachment`: an agent @-mentioned in the prompt.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AgentAttachment {
    pub name: String,
}

/// `SkillAttachment`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SkillAttachment {
    pub id: String,
    pub name: String,
    pub text: Option<String>,
}

/// `Shell.Status` (from `./shell.js`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ShellStatus {
    #[default]
    Running,
    Exited,
    Timeout,
    Killed,
}

impl ShellStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            ShellStatus::Running => "running",
            ShellStatus::Exited => "exited",
            ShellStatus::Timeout => "timeout",
            ShellStatus::Killed => "killed",
        }
    }
}

// ---------------------------------------------------------------------------
// Tool content (from `./tool.js`)
// ---------------------------------------------------------------------------

/// `Tool.TextContent`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TextContent {
    pub text: String,
}

/// `Tool.FileContent`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileContent {
    pub uri: String,
    pub mime: String,
    pub name: Option<String>,
}

/// `Tool.Content` union.
#[derive(Debug, Clone, PartialEq)]
pub enum Content {
    Text(TextContent),
    File(FileContent),
}

impl Default for Content {
    fn default() -> Self {
        Content::Text(TextContent::default())
    }
}

impl Content {
    pub fn kind(&self) -> &'static str {
        match self {
            Content::Text(_) => "text",
            Content::File(_) => "file",
        }
    }
}

// ---------------------------------------------------------------------------
// Message variants
// ---------------------------------------------------------------------------

/// Agent selection message.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AgentSelected {
    pub base: Base,
    pub agent: String,
    pub previous: Option<String>,
}

/// Model selection message.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelSelected {
    pub base: Base,
    pub model: ModelRef,
    pub previous: Option<ModelRef>,
}

/// Location switch message.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LocationSwitched {
    pub base: Base,
    pub location: LocationRef,
    pub projectID: Option<String>,
    pub subpath: Option<String>,
    pub previous: Option<PreviousLocation>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PreviousLocation {
    pub location: LocationRef,
    pub projectID: Option<String>,
    pub subpath: Option<String>,
}

/// User prompt message. The `text`/`files`/`agents`/`skills` fields are read
/// by the session search index's SQL; a rename needs its `Version` bumped.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct User {
    pub base: Base,
    pub text: String,
    pub files: Option<Vec<FileAttachment>>,
    pub agents: Option<Vec<AgentAttachment>>,
    pub skills: Option<Vec<SkillAttachment>>,
}

/// A `User` whose files may stay on the server, for clients that opt into
/// `experimental-media-uri`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MediaUser {
    pub base: Base,
    pub text: String,
    pub files: Option<Vec<FileAttachment>>,
}

/// Synthetic message.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Synthetic {
    pub base: Base,
    pub text: String,
    pub description: Option<String>,
}

/// System message.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct System {
    pub base: Base,
    /// The model-facing update text, frozen at emit time.
    pub text: String,
    /// A short human-readable summary for transcript display.
    pub description: Option<String>,
}

/// Skill invocation message.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Skill {
    pub base: Base,
    /// `SkillSchema.ID`.
    pub skill: String,
    /// `SkillSchema.Name`.
    pub name: String,
    pub text: String,
}

/// Shell session message.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Shell {
    pub base: Base,
    /// `ShellSchema.ID`.
    pub shellID: String,
    pub command: String,
    pub status: ShellStatus,
    pub exit: Option<f64>,
    /// `ShellSchema.Output` - paged shell output.
    pub output: Option<ShellOutput>,
    pub time: ShellTime,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShellOutput {
    pub output: String,
    pub cursor: u32,
    pub size: u32,
    pub truncated: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShellTime {
    pub created: f64,
    pub completed: Option<f64>,
}

// ---------------------------------------------------------------------------
// Tool state
// ---------------------------------------------------------------------------

/// `ToolState.Streaming`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolStateStreaming {
    /// Raw streaming input text.
    pub input: String,
}

/// `ToolState.Running`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolStateRunning {
    pub input: Vec<(String, JsonValue)>,
    pub metadata: Vec<(String, JsonValue)>,
}

/// `ToolState.Completed`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolStateCompleted {
    pub input: Vec<(String, JsonValue)>,
    pub content: Vec<Content>,
    pub metadata: Option<Vec<(String, JsonValue)>>,
}

/// `ToolState.Error`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolStateError {
    pub input: Vec<(String, JsonValue)>,
    pub error: SessionError,
    pub content: Option<Vec<Content>>,
    pub metadata: Option<Vec<(String, JsonValue)>>,
}

/// `ToolState` tagged union.
#[derive(Debug, Clone, PartialEq)]
pub enum ToolState {
    Streaming(ToolStateStreaming),
    Running(ToolStateRunning),
    Completed(ToolStateCompleted),
    Error(ToolStateError),
}

impl Default for ToolState {
    fn default() -> Self {
        ToolState::Streaming(ToolStateStreaming::default())
    }
}

impl ToolState {
    pub fn status(&self) -> &'static str {
        match self {
            ToolState::Streaming(_) => "streaming",
            ToolState::Running(_) => "running",
            ToolState::Completed(_) => "completed",
            ToolState::Error(_) => "error",
        }
    }
}

// ---------------------------------------------------------------------------
// Assistant content
// ---------------------------------------------------------------------------

/// `Assistant.Tool`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AssistantTool {
    pub id: String,
    pub name: String,
    pub executed: Option<bool>,
    pub native: Option<Native>,
    pub state: ToolState,
    pub time: AssistantToolTime,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct AssistantToolTime {
    pub created: f64,
    pub ran: Option<f64>,
    pub completed: Option<f64>,
}

/// `Assistant.Text`. The `text` field is read by the session search index's
/// SQL; a rename needs its `Version` bumped.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AssistantText {
    pub text: String,
    pub native: Option<Native>,
}

/// `Assistant.Reasoning`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AssistantReasoning {
    pub text: String,
    pub native: Option<Native>,
    pub time: Option<AssistantReasoningTime>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct AssistantReasoningTime {
    pub created: f64,
    pub completed: Option<f64>,
}

/// `AssistantContent` union.
#[derive(Debug, Clone, PartialEq)]
pub enum AssistantContent {
    Text(AssistantText),
    Reasoning(AssistantReasoning),
    Tool(AssistantTool),
}

impl Default for AssistantContent {
    fn default() -> Self {
        AssistantContent::Text(AssistantText::default())
    }
}

impl AssistantContent {
    pub fn kind(&self) -> &'static str {
        match self {
            AssistantContent::Text(_) => "text",
            AssistantContent::Reasoning(_) => "reasoning",
            AssistantContent::Tool(_) => "tool",
        }
    }
}

/// `Assistant.Retry`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AssistantRetry {
    /// `PositiveInt`.
    pub attempt: u32,
    pub at: f64,
    pub error: SessionError,
}

/// Assistant snapshot window.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AssistantSnapshot {
    pub start: Option<SnapshotID>,
    pub end: Option<SnapshotID>,
    pub files: Option<Vec<String>>,
}

/// Assistant time stamps.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AssistantTime {
    pub created: f64,
    /// When the provider streamed the first output token, before the rest of
    /// the response.
    pub firstToken: Option<f64>,
    /// When the provider response body ended, before tool settlement.
    pub streamed: Option<f64>,
    /// The session search index waits for this before indexing the message.
    pub completed: Option<f64>,
}

/// `Assistant` message.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Assistant {
    pub base: Base,
    pub agent: String,
    pub model: ModelRef,
    /// Read by the session search index's SQL; a rename needs its `Version` bumped.
    pub content: Vec<AssistantContent>,
    pub snapshot: Option<AssistantSnapshot>,
    pub finish: Option<FinishReason>,
    pub rawFinish: Option<String>,
    /// Step-level native data, such as a provider's reason for blocking a response.
    pub native: Option<Native>,
    pub cost: Option<Money>,
    pub tokens: Option<TokenUsageInfo>,
    pub error: Option<SessionError>,
    pub retry: Option<AssistantRetry>,
    pub time: AssistantTime,
}

// ---------------------------------------------------------------------------
// Compaction
// ---------------------------------------------------------------------------

/// Compaction trigger reason: "auto" | "manual".
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CompactionReason {
    #[default]
    Auto,
    Manual,
}

impl CompactionReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            CompactionReason::Auto => "auto",
            CompactionReason::Manual => "manual",
        }
    }
}

/// `Compaction.Running`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CompactionRunning {
    pub base: Base,
    pub reason: CompactionReason,
    pub summary: String,
}

/// `Compaction.Completed`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CompactionCompleted {
    pub base: Base,
    pub reason: CompactionReason,
    pub model: Option<ModelRef>,
    /// A provider compaction stores its replacement window in
    /// `native.messages`, replayed instead of `summary`.
    pub native: Option<Native>,
    /// Read by the session search index's SQL; a rename needs its `Version` bumped.
    pub summary: String,
    /// Usage of the compaction request itself, not the size of the resulting context.
    pub cost: Option<Money>,
    pub tokens: Option<TokenUsageInfo>,
}

/// `Compaction.Failed`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CompactionFailed {
    pub base: Base,
    pub reason: CompactionReason,
    pub error: SessionError,
    /// Usage of the compaction request itself, not the size of the resulting context.
    pub cost: Option<Money>,
    pub tokens: Option<TokenUsageInfo>,
}

/// `Compaction` tagged union.
#[derive(Debug, Clone, PartialEq)]
pub enum Compaction {
    Running(CompactionRunning),
    Completed(CompactionCompleted),
    Failed(CompactionFailed),
}

impl Default for Compaction {
    fn default() -> Self {
        Compaction::Running(CompactionRunning::default())
    }
}

impl Compaction {
    pub fn status(&self) -> &'static str {
        match self {
            Compaction::Running(_) => "running",
            Compaction::Completed(_) => "completed",
            Compaction::Failed(_) => "failed",
        }
    }
}

// ---------------------------------------------------------------------------
// Idle marker and the Info union
// ---------------------------------------------------------------------------

/// Marks the Session going idle: every step since the previous marker belongs
/// to one turn, including prompts steered in while it was busy. A shutdown
/// does not record one, since the resumed execution continues the same turn.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Idle {
    pub base: Base,
    /// "succeeded" | "failed" | "interrupted".
    pub outcome: String,
    pub error: Option<SessionError>,
}

/// `Session.Message.Info` - the full message union.
#[derive(Debug, Clone, PartialEq)]
pub enum Info {
    AgentSelected(AgentSelected),
    ModelSelected(ModelSelected),
    LocationSwitched(LocationSwitched),
    User(User),
    Synthetic(Synthetic),
    System(System),
    Skill(Skill),
    Shell(Shell),
    Assistant(Assistant),
    Compaction(Compaction),
    Idle(Idle),
}

impl Default for Info {
    fn default() -> Self {
        Info::Synthetic(Synthetic::default())
    }
}

impl Info {
    /// The discriminant tag, `Info["type"]`.
    pub fn kind(&self) -> &'static str {
        match self {
            Info::AgentSelected(_) => "agent-switched",
            Info::ModelSelected(_) => "model-switched",
            Info::LocationSwitched(_) => "location-switched",
            Info::User(_) => "user",
            Info::Synthetic(_) => "synthetic",
            Info::System(_) => "system",
            Info::Skill(_) => "skill",
            Info::Shell(_) => "shell",
            Info::Assistant(_) => "assistant",
            Info::Compaction(_) => "compaction",
            Info::Idle(_) => "idle",
        }
    }

    /// Message id from the shared base, when present.
    pub fn id(&self) -> &str {
        match self {
            Info::AgentSelected(v) => &v.base.id,
            Info::ModelSelected(v) => &v.base.id,
            Info::LocationSwitched(v) => &v.base.id,
            Info::User(v) => &v.base.id,
            Info::Synthetic(v) => &v.base.id,
            Info::System(v) => &v.base.id,
            Info::Skill(v) => &v.base.id,
            Info::Shell(v) => &v.base.id,
            Info::Assistant(v) => &v.base.id,
            Info::Compaction(v) => match v {
                Compaction::Running(x) => &x.base.id,
                Compaction::Completed(x) => &x.base.id,
                Compaction::Failed(x) => &x.base.id,
            },
            Info::Idle(v) => &v.base.id,
        }
    }

    /// Validation sketch for `Session.Message.Info`.
    pub fn validate(&self) -> Result<(), String> {
        if !self.id().starts_with("msg_") {
            return Err(format!("invalid message id: {}", self.id()));
        }
        if let Info::Assistant(assistant) = self {
            if assistant.content.is_empty() {
                return Err("assistant message requires content".to_string());
            }
        }
        Ok(())
    }
}

/// `Session.Message.MediaInfo` - `Info` with `MediaUser` for clients that opt
/// into `experimental-media-uri`.
#[derive(Debug, Clone, PartialEq)]
pub enum MediaInfo {
    AgentSelected(AgentSelected),
    ModelSelected(ModelSelected),
    LocationSwitched(LocationSwitched),
    MediaUser(MediaUser),
    Synthetic(Synthetic),
    System(System),
    Skill(Skill),
    Shell(Shell),
    Assistant(Assistant),
    Compaction(Compaction),
    Idle(Idle),
}

impl Default for MediaInfo {
    fn default() -> Self {
        MediaInfo::Synthetic(Synthetic::default())
    }
}

impl MediaInfo {
    pub fn kind(&self) -> &'static str {
        match self {
            MediaInfo::AgentSelected(_) => "agent-switched",
            MediaInfo::ModelSelected(_) => "model-switched",
            MediaInfo::LocationSwitched(_) => "location-switched",
            MediaInfo::MediaUser(_) => "user",
            MediaInfo::Synthetic(_) => "synthetic",
            MediaInfo::System(_) => "system",
            MediaInfo::Skill(_) => "skill",
            MediaInfo::Shell(_) => "shell",
            MediaInfo::Assistant(_) => "assistant",
            MediaInfo::Compaction(_) => "compaction",
            MediaInfo::Idle(_) => "idle",
        }
    }
}
