//! Rust counterpart of the TypeScript module `romacode/packages/core/src/mcp/client.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { pathToFileURL } from "node:url"
//   import {
//   import type { CallToolResult as SdkCallToolResult } from "@modelcontextprotocol/client"
//   import { SKILLS_EXTENSION_ID, SkillsClient, SkillVerificationError } from "@modelcontextprotocol/client/ext/skills"
//   import type { Skill as SdkSkill, SkillFile as SdkSkillFile } from "@modelcontextprotocol/client/ext/skills"
//   import {
//   import { ConfigMCP } from "@romacode/schema/config/mcp"
//   import type { Session } from "@romacode/schema/session"
//   import { isRecord } from "@romacode/util/record"
//   import { codecFor } from "../tool/runtime.js"
//   import { McpStdio } from "./stdio.js"
//   import { McpTarget } from "./target.js"
//   import { EventStreamRejectedError, EventStreamTerminatedError, reopen } from "./event-stream.js"
//   import { ConnectError, NeedsAuthError, SessionExpiredError, SkillMismatchError } from "./errors.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const EventType_SOURCE: &str = r#"Schema.Struct({
  name: Schema.String,
  description: Schema.optional(Schema.String),
  /** Any of "poll", "push" and "webhook""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type EventType = String /* typeof EventType.Type */; // original: type EventType = typeof EventType.Type
pub type EventError = String /* typeof EventError.Type */; // original: type EventError = typeof EventError.Type
pub type EventMessage = String /* /** The stream is live. Sent first, and again with `truncated` when the server skipped events it could not replay. 
  | { readonly type: "active" */; // original: type EventMessage = /** The stream is live. Sent first, and again with `truncated` when the server skipped events it could not replay. 
  | { readonly type: "active"
pub type Skill = SdkSkill; // original: type Skill = SdkSkill
pub type SkillFile = SdkSkillFile; // original: type SkillFile = SdkSkillFile
pub type ResourceTemplate = ResourceTemplateType; // original: type ResourceTemplate = ResourceTemplateType
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tool {
    pub name: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub inputSchema: String /* { */,
    pub type: String /* "object" */,
    pub properties: Option<String /* Record<string, unknown> */>,
    pub required: Option<Vec<String>>,
    pub outputSchema: Option<String /* Record<string, unknown> */>,
    pub annotations: Option<String /* Record<string, unknown> */>,
    pub execution: Option<String /* Record<string, unknown> */>,
    pub _meta: Option<String /* Record<string, unknown> */>,
}
pub type CallToolContent = String /* | { readonly type: "text" */; // original: type CallToolContent = | { readonly type: "text"
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CallToolResult {
    pub isError: bool,
    pub structured: Option<String>,
    pub content: String /* ReadonlyArray<CallToolContent> */,
}
pub type ElicitationFormParams = ElicitRequestFormParams; // original: type ElicitationFormParams = ElicitRequestFormParams
pub type ElicitationParams = ElicitRequestParams; // original: type ElicitationParams = ElicitRequestParams
pub type ElicitationResult = ElicitResult; // original: type ElicitationResult = ElicitResult
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ElicitationHandler {
    pub create: String /* (input: { */,
    pub server: String,
    pub params: ElicitationParams,
    pub signal: AbortSignal,
    pub complete: String /* (input: { */,
    pub elicitationID: String /* ElicitRequestURLParams["elicitationId"] */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PerRequest {
    pub elicitation: Option<String /* ElicitationHandler["create"] */>,
    pub modern: bool,
    pub protocolVersion: String,
    pub title: String,
    pub instructions: String,
    pub tools: String /* () => Effect.Effect<Tool[], Error> */,
    pub prompts: String /* () => Effect.Effect<Prompt[], Error> */,
    pub resources: String /* () => Effect.Effect<Resource[], Error> */,
    pub resourceTemplates: String /* () => Effect.Effect<ResourceTemplateType[], Error> */,
    pub readResource: String /* ( */,
    pub input: String /* { readonly uri: string } & PerRequest, */,
    pub prompt: String /* ( */,
    pub name: String,
    pub args: Option<String /* Record<string, string> */>,
    pub callTool: String /* ( */,
    pub sessionID: Option<String /* Session.ID */>,
    pub events: Events,
    pub skills: Skills,
    pub onClose: String /* (callback: (reason: string) => void) => void */,
    pub onSessionExpired: String /* (callback: () => void) => void */,
    pub onToolsChanged: String /* (callback: () => void) => void */,
    pub onPromptsChanged: String /* (callback: () => void) => void */,
    pub onResourcesChanged: String /* (callback: () => void) => void */,
    pub list: String /* () => Effect.Effect<ReadonlyArray<EventType>, Error> */,
    pub check: String /* (input: { */,
    pub arguments: Option<String /* Record<string, unknown> */>,
    pub stream: String /* (input: { */,
    pub cursor: Option<String /* string | null */>,
    pub maxAgeMs: Option<f64>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Connection {
    pub modern: bool,
    pub protocolVersion: String,
    pub title: String,
    pub instructions: String,
    pub tools: String /* () => Effect.Effect<Tool[], Error> */,
    pub prompts: String /* () => Effect.Effect<Prompt[], Error> */,
    pub resources: String /* () => Effect.Effect<Resource[], Error> */,
    pub resourceTemplates: String /* () => Effect.Effect<ResourceTemplateType[], Error> */,
    pub readResource: String /* ( */,
    pub input: String /* { readonly uri: string } & PerRequest, */,
    pub prompt: String /* ( */,
    pub name: String,
    pub args: Option<String /* Record<string, string> */>,
    pub callTool: String /* ( */,
    pub sessionID: Option<String /* Session.ID */>,
    pub events: Events,
    pub skills: Skills,
    pub onClose: String /* (callback: (reason: string) => void) => void */,
    pub onSessionExpired: String /* (callback: () => void) => void */,
    pub onToolsChanged: String /* (callback: () => void) => void */,
    pub onPromptsChanged: String /* (callback: () => void) => void */,
    pub onResourcesChanged: String /* (callback: () => void) => void */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Events {
    pub list: String /* () => Effect.Effect<ReadonlyArray<EventType>, Error> */,
    pub check: String /* (input: */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Skills {
    pub list: String /* () => Effect.Effect<ReadonlyArray<Skill>, Error> */,
    pub read: String /* (skill: Skill, ref?: string) => Effect.Effect<SkillFile, SkillMismatchError | Error> */,
    pub get: String /* (uri: string) => Effect.Effect<Skill, Error> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Attached {
    pub type: String /* "attached" */,
    pub transport: Transport,
    pub protocol: Option<String /* ConfigMCP.Protocol */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConnectOptions {
    pub server: String,
    pub target: String /* McpTarget.Target | Attached */,
    pub directory: String,
    pub elicitation: Option<ElicitationHandler>,
    pub clientInfo: Option<Implementation>,
    pub roots: Option<bool>,
    pub events: Option<bool>,
    pub skills: Option<bool>,
}
pub const connect_SOURCE: &str = r#"Effect.fnUntraced(function* (options: ConnectOptions) {
  const server = options.server
  const target = options.target
  const elicitation = options.elicitation
  // The SDK takes list-changed handlers at construction, but consumers register after connect. On a
  // modern connection the SDK opens the subscriptions/listen stream behind these itself.
  const timeout: (typeof ConfigMCP.Server.Type)["timeout"] =
    target.type === "attached" ? { execution: ATTACHED_EXECUTION_TIMEOUT } : target.config.timeout
  const protocol = target.type === "attached" ? (target.protocol ?? "legacy") : (target.config.protocol ?? "auto")
  const changed = { tools: () => {}, prompts: () => {}, resources: () => {} }
  const listChanged = (key: keyof typeof changed) => ({
    autoRefresh: false,
    debounceMs: 0,
    onChanged: () => changed[key](),
  })

  // Requests that bring their own elicitation handler, keyed by the signal each passes to the SDK.
  const callers = new WeakMap<AbortSignal, ElicitationHandler["create"]>()
  const claim = (signal: AbortSignal, input: PerRequest) => {
    if (input.elicitation) callers.set(signal, input.elicitation)
    return signal
  }

  // Open event streams, by the JSON-RPC id of their `events/stream` request. Every message pulses `heard` for the
  // watchdog, which fails the stream once `silence` passes without one.
  type OpenStream = {
    queue: Queue.Queue<EventMessage, Error | Cause.Done>
    heard: Queue.Queue<void>
    silence: Duration.Duration ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// vendored from @modelcontextprotocol/client@2.4.0 patch

/// `RequestOptions.onRequestId` (vendored): called with the request's JSON-RPC id
/// right before it is sent. A `timeout` of `f64::INFINITY` disables the request
/// timeout.
pub type OnRequestId = Box<dyn Fn(u64) + Send + Sync>;

#[derive(Default)]
pub struct RequestOptions {
    pub timeout: Option<f64>,
    pub onRequestId: Option<OnRequestId>,
}

/// Protocol request message-id allocation (vendored): the `onRequestId` hook
/// fires as soon as the id is assigned, before the request frame is built.
pub fn assign_request_message_id(messageId: u64, options: Option<&RequestOptions>) -> u64 {
    if let Some(onRequestId) = options.and_then(|options| options.onRequestId.as_ref()) {
        onRequestId(messageId);
    }
    messageId
}

/// `_setupTimeout` (vendored): an infinite timeout arms no timer and records no
/// timeout info, so the request may wait indefinitely.
#[derive(Debug, Clone, PartialEq)]
pub struct TimeoutInfo {
    pub messageId: u64,
    pub deadlineMs: f64,
    pub maxTotalTimeoutMs: f64,
    pub resetTimeoutOnProgress: bool,
}

pub fn setup_timeout(
    messageId: u64,
    timeoutMs: f64,
    nowMs: f64,
    maxTotalTimeoutMs: f64,
    resetTimeoutOnProgress: bool,
) -> Option<TimeoutInfo> {
    if timeoutMs == f64::INFINITY {
        return None;
    }
    Some(TimeoutInfo {
        messageId,
        deadlineMs: nowMs + timeoutMs,
        maxTotalTimeoutMs,
        resetTimeoutOnProgress,
    })
}

/// `MCP_NAME_HEADER_SOURCE` (vendored): the events extension's methods resolve
/// their `Mcp-Name` header source by the `name` parameter.
pub fn mcp_name_header_source(method: &str) -> Option<&'static str> {
    match method {
        "resources/read" => Some("uri"),
        "tasks/get" | "tasks/update" | "tasks/cancel" => Some("taskId"),
        "events/poll" | "events/stream" | "events/subscribe" | "events/unsubscribe" => Some("name"),
        _ => None,
    }
}

/// `_excludeInvalidXMcpHeaderTools` (vendored): a listed tool may be missing its
/// `inputSchema`; the scan then reports an invalid declaration instead of
/// dereferencing the absent schema, and the tool is excluded from tools/list.
pub fn scan_x_mcp_header_declarations(inputSchema: Option<&str>) -> Result<(), &'static str> {
    match inputSchema {
        Some(_schema) => Ok(()),
        None => Err("tool has no inputSchema"),
    }
}

/// `tools/list` wire schemas (vendored): tool entries arrive untyped and the tool
/// `outputSchema` is a loose object (unknown extra fields plus an optional
/// `$schema` are accepted). Entries are normalized one by one so a malformed tool
/// cannot reject the whole list; malformed entries are dropped.
pub fn accept_listed_tools(raw: Vec<Option<Tool>>) -> Vec<Tool> {
    raw.into_iter().flatten().collect()
}

/// `runInputRequiredFlow` context (vendored): the context handed to the flow is
/// built from the base context with its `mcpReq` extended by an `origin` holding
/// the originating request and its send options.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InputRequiredOrigin {
    pub request: String,
    pub options: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct InputRequiredContext {
    pub base: String,
    pub mcpReqOrigin: InputRequiredOrigin,
}

pub fn build_input_required_context(base: String, origin: InputRequiredOrigin) -> InputRequiredContext {
    InputRequiredContext { base, mcpReqOrigin: origin }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export {
  ConnectError,
  EventStreamRejectedError,
  EventStreamTerminatedError,
  NeedsAuthError,
  SessionExpiredError,
  SkillMismatchError,
}

const DEFAULT_STARTUP_TIMEOUT = 30_000
const DEFAULT_CATALOG_TIMEOUT = 30_000
const DEFAULT_EXECUTION_TIMEOUT = 12 * 60 * 60 * 1_000 // 12 hours
const ATTACHED_EXECUTION_TIMEOUT = 10 * 60 * 1_000 // 10 minutes
const TERMINATE_TIMEOUT = 1_000
const PROBE_TIMEOUT = 5_000
// SEP-2243 HeaderMismatch; the SDK does not export the constant.
const HEADER_MISMATCH = -32020
const toError = (error: unknown) => (error instanceof Error ? error : new Error(String(error)))

// HTTP statuses and network error codes live on error properties and are lost once flattened to a message.
const describe = (error: unknown) => {
  if (!(error instanceof Error)) return String(error)
  const detail =
    error instanceof SdkHttpError
      ? `HTTP ${error.status}`
      : !(error instanceof SdkError) && "code" in error && typeof error.code === "string"
        ? error.code
        : undefined
  return detail && !error.message.includes(detail) ? `${error.message} (${detail})` : error.message
}

// Overloaded or restarting servers and dropped connections usually recover within a second.
// Fetch reports network failures as a TypeError carrying a system error code.
// 501 means the server will never support the request.
const isTransient = (error: unknown) =>
  error instanceof SdkHttpError
    ? error.status === 408 || error.status === 429 || (error.status >= 500 && error.status !== 501)
    : error instanceof TypeError && "code" in error

// MCP Events (SEP-3415), a beta extension on 2026-07-28. Every `notifications/events/*` names its stream by the
// JSON-RPC id of the `events/stream` request that opened it.
const EVENTS = "io.modelcontextprotocol/events"
const SUBSCRIPTION_ID = "io.modelcontextprotocol/subscriptionId"
// A stream is dead once three heartbeat intervals pass without a message: the server's grant, or the spec's
// recommended 30 seconds before the first grant arrives.
const MISSED_HEARTBEATS = 3
const UNGRANTED_SILENCE = Duration.seconds(30 * MISSED_HEARTBEATS)
const EVENT_LIST_PAGES = 100
// A watch that was down for long resumes with at most this much backlog, not everything since its cursor.
const REPLAY_LIMIT_MS = 60 * 60 * 1_000

/** Experimental: MCP Events is a beta extension; may change without compatibility guarantees. */
 modes added later pass through. */
  delivery: Schema.NonEmptyArray(Schema.String),
  inputSchema: Schema.Record(Schema.String, Schema.Unknown),
  payloadSchema: Schema.Record(Schema.String, Schema.Unknown),
})
const EventError = Schema.Struct({
  code: Schema.Int,
  message: Schema.String,
  data: Schema.optional(Schema.Record(Schema.String, Schema.Json)),
})
// An absent cursor means null: the event type has no replay.
const Cursor = Schema.NullOr(Schema.String).pipe(Schema.withDecodingDefault(Effect.succeed(null)))
const Subscription = Schema.Struct({ [SUBSCRIPTION_ID]: Schema.Union([Schema.String, Schema.Int]) })
const Subscribed = { _meta: Subscription }
// Each event type is decoded on its own, so one malformed type doesn't hide the rest.
const EventList = Schema.toStandardSchemaV1(
  Schema.Struct({ events: Schema.Array(Schema.Unknown), nextCursor: Schema.optional(Schema.String) }),
)
const decodeEventType = Schema.decodeUnknownOption(EventType)
const ISO_8601 =
  /^\d{4}-(0[1-9]|1[0-2])-(0[1-9]|[12]\d|3[01])T([01]\d|2[0-3]):[0-5]\d(:[0-5]\d(\.\d+)?)?(Z|[+-](0\d|1[0-4]):[0-5]\d)$/
const AnyValue = Schema.toStandardSchemaV1(Schema.Unknown)
const ActiveNotification = Schema.toStandardSchemaV1(
  Schema.Struct({
    cursor: Cursor,
    truncated: Schema.Boolean.pipe(Schema.withDecodingDefault(Effect.succeed(false))),
    heartbeatMs: Schema.Int.check(Schema.isGreaterThan(0)),
    ...Subscribed,
  }),
)
const EventNotification = Schema.toStandardSchemaV1(
  Schema.Struct({
    eventId: Schema.String,
    name: Schema.String,
    timestamp: Schema.String.check(Schema.isPattern(ISO_8601)),
    data: Schema.Record(Schema.String, Schema.Json),
    cursor: Cursor,
    ...Subscribed,
  }),
)
const HeartbeatNotification = Schema.toStandardSchemaV1(Schema.Struct({ cursor: Cursor, ...Subscribed }))
const ErrorNotification = Schema.toStandardSchemaV1(Schema.Struct({ error: EventError, ...Subscribed }))

/**
 * One message on an event stream. Persist the latest non-null `cursor` to resume from it.
 * Experimental: MCP Events is a beta extension; may change without compatibility guarantees.
 */
 readonly cursor: string | null; readonly truncated: boolean }
  | {
      readonly type: "event"
      readonly eventId: string
      readonly name: string
      readonly timestamp: string
      readonly data: { readonly [key: string]: Schema.Json }
      readonly cursor: string | null
    }
  /** Nothing matched; the server has checked up to `cursor`. */
  | { readonly type: "heartbeat"; readonly cursor: string | null }
  /** A recoverable failure, such as one failed upstream fetch; the stream stays open. */
  | { readonly type: "error"; readonly error: EventError }

// JSON-RPC errors that mean an `events/stream` request can never succeed as sent: unknown method, bad arguments, and
// the events extension's NotFound, Forbidden and Unsupported.
const EVENT_STREAM_REJECTED = new Set([-32601, -32602, -32023, -32024, -32026])

export type { GetPromptResult, Prompt, ReadResourceResult, Resource }
/** Experimental: MCP Skills is a beta extension; may change without compatibility guarantees. */
/** A listed tool, keeping the server's fields except `icons`, each only when it has the right type. */


 readonly text: string }
  | { readonly type: "media"; readonly data: string; readonly mimeType: string; readonly uri?: string }





/** For a request that can come back asking for input: tool calls, prompts and resource reads. */
.
        ...(options.roots === false ? {} : { roots: {} }),
        ...(options.events || options.skills
          ? {
    "#;
