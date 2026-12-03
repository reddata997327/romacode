//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type {
//   import type { Config } from "../config"
//   import type { Todo } from "../util/todo"
//   import type { CliRenderer } from "@opentui/core"
//   import type { SessionInbox } from "@romacode/schema/session-inbox"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunFilePart {
    pub type: String /* "file" */,
    pub url: String,
    pub filename: String,
    pub mime: String,
}
pub type RunPromptPart = String /* | {
      type: "file"
      url: string
      filename?: string
      mime?: string
      description?: string
      source?: {
        type: string
        text: { start: number */; // original: type RunPromptPart = | {
      type: "file"
      url: string
      filename?: string
      mime?: string
      description?: string
      source?: {
        type: string
        text: { start: number
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunCommand {
    pub name: String,
    pub description: Option<String>,
    pub source: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunProvider {
    pub id: String,
    pub name: String,
    pub models: String /* Record<string, RunProviderModel> */,
}
pub type RunDelivery = String /* SessionInbox.Delivery */; // original: type RunDelivery = SessionInbox.Delivery
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunPrompt {
    pub messageID: Option<String>,
    pub text: String,
    pub parts: Vec<RunPromptPart>,
    pub delivery: Option<RunDelivery>,
    pub mode: Option<String /* "shell" */>,
    pub command: Option<String /* { */>,
    pub name: String,
    pub arguments: String,
    pub source: Option<String>,
}
pub type FooterQueuedPrompt = String /* {
  messageID: string
  prompt: RunPrompt
  delivery: RunDelivery
  skills?: ReadonlyArray<{ id: string */; // original: type FooterQueuedPrompt = {
  messageID: string
  prompt: RunPrompt
  delivery: RunDelivery
  skills?: ReadonlyArray<{ id: string
#[derive(Debug, Clone, PartialEq)]
pub enum QueuedPromptAction {
    Steer,
    Queue,
    Cancel,
}
impl QueuedPromptAction {
    pub fn as_str(&self) -> &'static str {
        match self {
            QueuedPromptAction::Steer => "steer",
            QueuedPromptAction::Queue => "queue",
            QueuedPromptAction::Cancel => "cancel",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunAgent {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub color: Option<String>,
    pub mode: String /* "subagent" | "primary" | "all" */,
    pub hidden: bool,
}
pub type RunReference = String /* ReferenceListOutput["data"][number] */; // original: type RunReference = ReferenceListOutput["data"][number]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunInput {
    pub sdk: RomacodeClient,
    pub location: LocationGetOutput,
    pub agent: String,
    pub model: PromptModel,
    pub variant: String,
    pub files: Vec<RunFilePart>,
    pub demo: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MiniHost {
    pub version: String,
    pub terminal: String /* { */,
    pub stdin: String /* NodeJS.ReadStream */,
    pub platform: String /* NodeJS.Platform */,
    pub stdout: String /* { */,
    pub files: String /* { */,
    pub editor: String /* { */,
    pub value: String,
    pub cwd: String,
    pub renderer: CliRenderer,
    pub paths: String /* { */,
    pub home: String,
    pub signals: String /* { */,
    pub sigint: String /* { */,
    pub sigusr2: String /* { */,
    pub startup: String /* { */,
    pub showTiming: bool,
    pub diagnostics: String /* { */,
    pub trace: Option<String /* { */>,
    pub preferences: String /* { */,
}
#[derive(Debug, Clone, PartialEq)]
pub enum EntryKind {
    System,
    User,
    Assistant,
    Reasoning,
    Tool,
    Error,
}
impl EntryKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            EntryKind::System => "system",
            EntryKind::User => "user",
            EntryKind::Assistant => "assistant",
            EntryKind::Reasoning => "reasoning",
            EntryKind::Tool => "tool",
            EntryKind::Error => "error",
        }
    }
}
pub type FooterState = String /* {
  phase: FooterPhase
  status: string
  notice: string
  model: string
  usage: { tokens: number */; // original: type FooterState = {
  phase: FooterPhase
  status: string
  notice: string
  model: string
  usage: { tokens: number
pub type FooterPatch = String /* Partial<FooterState> */; // original: type FooterPatch = Partial<FooterState>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TurnSummary {
    pub agent: String,
    pub model: String,
    pub duration: String,
}
pub type ScrollbackOptions = String /* {
  suppressBackgrounds?: boolean
  shellOutput?: boolean
  mono?: boolean
  // The session.markdown setting */; // original: type ScrollbackOptions = {
  suppressBackgrounds?: boolean
  shellOutput?: boolean
  mono?: boolean
  // The session.markdown setting
pub type ToolSnapshot = String /* | ToolCodeSnapshot
  | ToolDiffSnapshot
  | ToolTaskSnapshot
  | ToolTodoSnapshot
  | ToolQuestionSnapshot */; // original: type ToolSnapshot = | ToolCodeSnapshot
  | ToolDiffSnapshot
  | ToolTaskSnapshot
  | ToolTodoSnapshot
  | ToolQuestionSnapshot
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MiniToolPart {
    pub partID: String,
    pub sessionID: String,
    pub messageID: String,
    pub type: Option<String /* "tool" */>,
    pub id: String,
    pub tool: String,
    pub state: MiniToolState,
}
pub type MiniPermissionRequest = String /* PermissionRequest & {
  tool?: SessionMessageAssistantTool
} */; // original: type MiniPermissionRequest = PermissionRequest & {
  tool?: SessionMessageAssistantTool
}
pub type MiniFormRequest = String /* FormInfo & {
  location?: LocationRef
} */; // original: type MiniFormRequest = FormInfo & {
  location?: LocationRef
}
#[derive(Debug, Clone, PartialEq)]
pub enum EntryLayout {
    Inline,
    Block,
}
impl EntryLayout {
    pub fn as_str(&self) -> &'static str {
        match self {
            EntryLayout::Inline => "inline",
            EntryLayout::Block => "block",
        }
    }
}
pub type RunEntryBody = String /* | { type: "none" }
  | { type: "text" */; // original: type RunEntryBody = | { type: "none" }
  | { type: "text"
pub type FooterView = String /* | { type: "prompt" }
  | { type: "permission" */; // original: type FooterView = | { type: "prompt" }
  | { type: "permission"
pub type FooterPromptRoute = String /* | { type: "composer" }
  | { type: "queued-menu" }
  | { type: "subagent-menu" }
  | { type: "subagent" */; // original: type FooterPromptRoute = | { type: "composer" }
  | { type: "queued-menu" }
  | { type: "subagent-menu" }
  | { type: "subagent"
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FooterSubagentTab {
    pub sessionID: String,
    pub label: String,
    pub description: String,
    pub status: String /* "running" | "completed" | "cancelled" | "error" */,
    pub title: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FooterSubagentDetail {
    pub commits: Vec<StreamCommit>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FooterSubagentState {
    pub tabs: Vec<FooterSubagentTab>,
    pub details: String /* Record<string, FooterSubagentDetail> */,
    pub forms: Vec<MiniFormRequest>,
}
pub type FooterEvent = String /* | {
      type: "history"
      history: RunPrompt[]
    }
  | {
      type: "agent"
      agent: string | undefined
    }
  | {
      type: "catalog"
      agents: RunAgent[]
      references: RunReference[]
      commands?: RunCommand[]
    }
  | {
      type: "models"
      providers: RunProvider[]
    }
  | {
      type: "variants"
      variants: string[]
      current: string | undefined
    }
  | {
      type: "queued.prompts"
      prompts: FooterQueuedPrompt[]
    }
  | {
      type: "first"
      first: boolean
    }
  | {
      type: "model"
      model: string
      selection: NonNullable<RunInput["model"]>
    }
  | { type: "turn.send" }
  | { type: "turn.idle" }
  | {
      type: "turn.duration"
      duration: string
    }
  | {
      type: "stream.patch"
      patch: FooterPatch
    }
  | {
      type: "stream.view"
      view: FooterView
    }
  | {
      type: "stream.subagent"
      state: FooterSubagentState
    } */; // original: type FooterEvent = | {
      type: "history"
      history: RunPrompt[]
    }
  | {
      type: "agent"
      agent: string | undefined
    }
  | {
      type: "catalog"
      agents: RunAgent[]
      references: RunReference[]
      commands?: RunCommand[]
    }
  | {
      type: "models"
      providers: RunProvider[]
    }
  | {
      type: "variants"
      variants: string[]
      current: string | undefined
    }
  | {
      type: "queued.prompts"
      prompts: FooterQueuedPrompt[]
    }
  | {
      type: "first"
      first: boolean
    }
  | {
      type: "model"
      model: string
      selection: NonNullable<RunInput["model"]>
    }
  | { type: "turn.send" }
  | { type: "turn.idle" }
  | {
      type: "turn.duration"
      duration: string
    }
  | {
      type: "stream.patch"
      patch: FooterPatch
    }
  | {
      type: "stream.view"
      view: FooterView
    }
  | {
      type: "stream.subagent"
      state: FooterSubagentState
    }
pub type PermissionReply = String /* Parameters<RomacodeClient["permission"]["reply"]>[0] */; // original: type PermissionReply = Parameters<RomacodeClient["permission"]["reply"]>[0]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FormReply {
    pub sessionID: String,
    pub formID: String,
    pub answer: FormAnswer,
    pub location: Option<LocationRef>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FormCancel {
    pub sessionID: String,
    pub formID: String,
    pub location: Option<LocationRef>,
}
pub type RunTuiConfig = String /* Pick<
  Config.Resolved,
  "keybinds" | "leader" | "theme" | "mini" | "prompt" | "session" | "cursor" | "animations"
> */; // original: type RunTuiConfig = Pick<
  Config.Resolved,
  "keybinds" | "leader" | "theme" | "mini" | "prompt" | "session" | "cursor" | "animations"
>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MiniSettings {
    pub thinking: String /* "show" | "hide" */,
    pub tools: String /* "show" | "hide" */,
    pub shell_output: String /* "show" | "hide" */,
    pub turn_summary: String /* "show" | "hide" */,
    pub footer: String /* "show" | "hide" */,
    pub splash: String /* "show" | "hide" */,
    pub work_spinner: String /* Config.MiniWorkSpinner */,
    pub mono: bool,
}
#[derive(Debug, Clone, PartialEq)]
pub enum MiniVerbosity {
    Quiet,
    Default,
    Everything,
}
impl MiniVerbosity {
    pub fn as_str(&self) -> &'static str {
        match self {
            MiniVerbosity::Quiet => "quiet",
            MiniVerbosity::Default => "default",
            MiniVerbosity::Everything => "everything",
        }
    }
}
pub type MiniSettingChange = String /* | {
      [Key in keyof MiniSettings]: { key: Key */; // original: type MiniSettingChange = | {
      [Key in keyof MiniSettings]: { key: Key
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StreamCommit {
    pub kind: EntryKind,
    pub text: String,
    pub image: Option<String>,
    pub phase: StreamPhase,
    pub source: StreamSource,
    pub compaction: Option<String /* true */>,
    pub summary: Option<TurnSummary>,
    pub messageID: Option<String>,
    pub partID: Option<String>,
    pub tool: Option<String>,
    pub directory: Option<String>,
    pub part: Option<SessionMessageAssistantTool>,
    pub interrupted: Option<bool>,
    pub toolState: Option<StreamToolState>,
    pub toolError: Option<String>,
    pub shell: Option<String /* { */>,
    pub command: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LocalReplayRow {
    pub commit: StreamCommit,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FooterApi {
    pub isClosed: bool,
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Shared type vocabulary for the direct interactive mode (`romacode mini`).
//
// Direct mode uses a split-footer terminal layout: immutable scrollback for the
// session transcript, and a mutable footer for prompt input, status, and
// permission/form UI. Every module in run/* shares these types to stay
// aligned on that two-lane model.
//
// Data flow through the system:
//
//   V2 events / demo actions → StreamCommit[] + FooterEvent[]
//     → stream.ts bridges to footer API
//       → footer.ts queues commits and patches the footer view
//         → OpenTUI split-footer renderer writes to terminal





type PromptModel = { providerID: string; modelID: string }

 end: number; value: string }
        [key: string]: unknown
      }
    }
  | { type: "agent"; name: string; source?: { start: number; end: number; value: string } }
  | { type: "skill"; id: string; source?: { start: number; end: number; value: string } }

type RunProviderModel = {
  name?: string
  cost?: {
    input: number
  }
  limit?: {
    context: number
  }
  status?: string
  variants?: Record<string, unknown>
}

 name: string }>
}

// The semantic role of a scrollback entry. Maps 1:1 to theme colors.
// Whether the assistant is actively processing a turn.
type FooterPhase = "idle" | "running"

// Full snapshot of footer status bar state. Every update replaces the whole
// object in the SolidJS signal so the view re-renders atomically.
 percent?: number; cost?: number } | undefined
  first: boolean
  interrupt: number
  exit: number
}

// A partial update to FooterState. The footer merges this onto the current state.
 defaults to rendered.
  markdown?: "source" | "rendered"
}

type ToolCodeSnapshot = {
  kind: "code"
  title: string
  content: string
  file?: string
}

type ToolDiffSnapshot = {
  kind: "diff"
  items: Array<{
    title: string
    diff: string
    file?: string
    deletions?: number
  }>
}

type ToolTaskSnapshot = {
  kind: "task"
  title: string
  rows: string[]
  tail: string
}

type ToolTodoSnapshot = {
  kind: "todo"
  items: Todo[]
}

type ToolQuestionSnapshot = {
  kind: "question"
  items: Array<{
    question: string
    answer: string
  }>
  tail: string
}

type MiniToolState =
  | {
      status: "completed"
      input: Record<string, unknown>
      output: string
      title?: string
      metadata?: Record<string, unknown>
      time: { start: number; end: number }
    }
  | {
      status: "error"
      input: Record<string, unknown>
      error: string
      metadata?: Record<string, unknown>
      time: { start: number; end: number }
    }

// Retained only for the noninteractive run JSON/V1 compatibility boundary.
// Interactive Mini commits carry SessionMessageAssistantTool directly.
 content: string }
  | { type: "code"; content: string; filetype?: string }
  | { type: "markdown"; content: string }
  | { type: "structured"; snapshot: ToolSnapshot }

// Which interactive surface the footer is showing. Only one view is active at
// a time. The transport drives transitions: when a permission arrives the view
// switches to "permission", and when the permission resolves it falls back to
// "prompt".
 request: MiniPermissionRequest }
  | { type: "form"; request: MiniFormRequest }

 sessionID: string }
  | { type: "command" }
  | { type: "agent" }
  | { type: "model" }
  | { type: "variant" }
  | { type: "settings" }

// Typed messages sent to RunFooter.event(). The prompt queue and stream
// transport both emit these to update footer state without reaching into
// internal signals directly.
 value: MiniSettings[Key] }
    }[keyof MiniSettings]
  | { key: "verbosity"; value: MiniVerbosity }

// Lifecycle phase of a scrollback entry. "start" opens the entry, "progress"
// appends content (coalesced in the footer queue), "final" closes it.
type StreamPhase = "start" | "progress" | "final"

type StreamSource = "assistant" | "reasoning" | "tool" | "system"

type StreamToolState = "running" | "completed" | "error"

// A single append-only commit to scrollback. The transport produces these from
// V2 events, and RunFooter.append() queues them for the next
// microtask flush. Once flushed, they become immutable terminal scrollback
// rows -- they cannot be rewritten.
// The public contract between the stream transport / prompt queue and
// the footer. RunFooter implements this. The transport and queue never
// touch the renderer directly -- they go through this interface."#;
