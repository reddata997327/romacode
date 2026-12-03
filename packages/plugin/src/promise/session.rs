//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/promise/session.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ExperimentalSessionApi, SessionApi } from "@romacode/client/promise/api"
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

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionPrompt {
    pub sessionID: String /* Session.ID */,
    pub messageID: String /* SessionMessage.ID */,
    pub prompt: String /* Types.DeepMutable<PromptInput.Prompt> */,
    pub metadata: Option<String /* Record<string, unknown> */>,
    pub delivery: String /* SessionInbox.Delivery */,
}
pub type SessionRequestOptions = String /* Types.DeepMutable<GenerationOptionsFields> & Record<string, unknown> */; // original: type SessionRequestOptions = Types.DeepMutable<GenerationOptionsFields> & Record<string, unknown>
pub type SessionRequestMessage = String /* Message & { readonly metadata?: Record<string, unknown> } */; // original: type SessionRequestMessage = Message & { readonly metadata?: Record<string, unknown> }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionRequest {
    pub sessionID: String /* Session.ID */,
    pub model: String /* Model.Ref */,
    pub system: Vec<SystemPart>,
    pub messages: Vec<SessionRequestMessage>,
    pub options: SessionRequestOptions,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionContext {
    pub agent: String /* Agent.ID */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionCompactionResult {
    pub summary: String,
    pub native: Option<String /* SessionMessage.Native */>,
    pub metadata: Option<String /* Record<string, unknown> */>,
    pub tokens: Option<String /* TokenUsage.Info */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionCompaction {
    pub result: Option<SessionCompactionResult>,
}
pub type SessionGenerate = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionTitle {
    pub result: Option<String>,
}
#[derive(Debug, Clone, PartialEq)]
pub enum SessionRequestKind {
    Primary,
    Compaction,
    Title,
    Generate,
}
impl SessionRequestKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            SessionRequestKind::Primary => "primary",
            SessionRequestKind::Compaction => "compaction",
            SessionRequestKind::Title => "title",
            SessionRequestKind::Generate => "generate",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionModelResolve {
    pub sessionID: String /* Session.ID */,
    pub agent: String /* Agent.ID */,
    pub kind: SessionRequestKind,
    pub model: String /* Model.Ref */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionModelRequest {
    pub sessionID: String /* Session.ID */,
    pub agent: String /* Agent.ID */,
    pub model: String /* Model.Ref */,
    pub kind: SessionRequestKind,
    pub baseURL: Option<String>,
    pub headers: String /* Record<string, string> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionHttpRequest {
    pub sessionID: String /* Session.ID */,
    pub agent: String /* Agent.ID */,
    pub model: String /* Model.Ref */,
    pub kind: SessionRequestKind,
    pub request: Request,
    pub response: Option<Response>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionHttpResponse {
    pub sessionID: String /* Session.ID */,
    pub agent: String /* Agent.ID */,
    pub model: String /* Model.Ref */,
    pub kind: SessionRequestKind,
    pub request: Request,
    pub response: Response,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionWebSocketHandshake {
    pub sessionID: String /* Session.ID */,
    pub agent: String /* Agent.ID */,
    pub model: String /* Model.Ref */,
    pub kind: SessionRequestKind,
    pub url: String,
    pub headers: String /* Record<string, string> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionWebSocketSend {
    pub sessionID: String /* Session.ID */,
    pub agent: String /* Agent.ID */,
    pub model: String /* Model.Ref */,
    pub kind: SessionRequestKind,
    pub frame: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionWebSocketReceive {
    pub sessionID: String /* Session.ID */,
    pub agent: String /* Agent.ID */,
    pub model: String /* Model.Ref */,
    pub kind: SessionRequestKind,
    pub frame: String,
}
pub type SessionRetryDecision = String /* { retry: false } | { retry: true */; // original: type SessionRetryDecision = { retry: false } | { retry: true
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionRetry {
    pub sessionID: String /* Session.ID */,
    pub agent: String /* Agent.ID */,
    pub model: String /* Model.Ref */,
    pub error: String /* SessionError.Error */,
    pub attempt: f64,
    pub decision: SessionRetryDecision,
}
pub type SessionIdleBackground = String /* | { readonly kind: "codemode" */; // original: type SessionIdleBackground = | { readonly kind: "codemode"
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionIdle {
    pub sessionID: String /* Session.ID */,
    pub background: String /* ReadonlyArray<SessionIdleBackground> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionHooks {
    pub fork: String /* { readonly sessionID: Session.ID } */,
    pub prompt: SessionPrompt,
    pub context: SessionContext,
    pub compaction: SessionCompaction,
    pub generate: SessionGenerate,
    pub title: SessionTitle,
    pub retry: SessionRetry,
}
pub type SessionDomain = String /* Pick<
  SessionApi,
  | "list"
  | "create"
  | "get"
  | "remove"
  | "switchAgent"
  | "switchModel"
  | "prompt"
  | "generate"
  | "command"
  | "compact"
  | "synthetic"
  | "interrupt"
  | "update"
  | "move"
  | "context"
> &
  Pick<ExperimentalSessionApi, "wait" | "instructions"> & {
    readonly hook: ModelHooks<SessionHooks>
  } */; // original: type SessionDomain = Pick<
  SessionApi,
  | "list"
  | "create"
  | "get"
  | "remove"
  | "switchAgent"
  | "switchModel"
  | "prompt"
  | "generate"
  | "command"
  | "compact"
  | "synthetic"
  | "interrupt"
  | "update"
  | "move"
  | "context"
> &
  Pick<ExperimentalSessionApi, "wait" | "instructions"> & {
    readonly hook: ModelHooks<SessionHooks>
  }

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Request overrides. Typed keys are generation settings; any other key is a provider option. */
/** A request message. `metadata` is the stored Session message's metadata, for reading only; it is not sent to the model. */
ng made. Auxiliary requests share the Session's
 * hook identity but need to be told apart from the agent loop.
 */
/**
 * Runs whenever a Session resolves the model for a request, before anything is built for it. `model` starts as the
 * Session's or agent's selection; change it to serve this request with another model from the same provider, including
 * models hidden from the picker. The Session keeps its selection, and the request and its records use the new model.
 * Router models such as GitHub Copilot's Auto use it. Experimental.
 */








/**
 * Connection a WebSocket-backed request opens or reuses. Runs once per model call before the
 * Session's socket is selected; changing `url` or `headers` reopens the socket. Experimental.
 */


/**
 * Outbound frame about to be written to the Session's socket, after the provider driver has built
 * it. Replacing `frame` sends the replacement verbatim; the driver still tracks state from the
 * provider's replies, so a rewrite that changes protocol meaning is on the plugin. Experimental.
 */


/**
 * Inbound frame read from the Session's socket, before the provider driver observes it. Replacing
 * `frame` hands the replacement to the driver verbatim. Experimental.
 */


 delay: number }



/**
 * Background work still running for the idle Session or one of its descendants. `sessionID` is
 * the Session that owns the job: the idle Session itself, or a descendant such as a subagent child.
 */
 readonly sessionID: Session.ID; readonly jobID: string }
  | {
      readonly kind: "shell"
      readonly sessionID: Session.ID
      readonly shellID: string
      readonly command: string
    }
  | {
      readonly kind: "subagent"
      readonly sessionID: Session.ID
      readonly childSessionID: Session.ID
      readonly agent: string
      readonly description: string
    }
  | {
      readonly kind: "image"
      readonly sessionID: Session.ID
      readonly path: string
      readonly model: string
    }
  | {
      readonly kind: "video"
      readonly sessionID: Session.ID
      readonly path: string
    }

/**
 * Runs when a Session finishes model work and has no pending input, just before it goes idle.
 * It does not run after interruption, failure, or control-only work such as a manual compaction.
 * Input admitted by the hook, such as a synthetic message, runs in the same execution instead
 * of the Session going idle.
 *
 * `background` lists work that is still running. When the Session's own shell or subagent finishes,
 * its notice wakes the Session and the hook runs again, so a plugin that waits for that work can
 * simply return. Work a descendant owns, such as a shell a subagent left running, wakes that
 * descendant instead, so it is listed for information only. Notices admitted with `resume: false`,
 * such as those recovered after a restart, wait for the next wake. Experimental.
 */"#;
