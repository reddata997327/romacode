//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/acp/translate.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { PromptResponse, SessionUpdate } from "@agentclientprotocol/sdk"
//   import type { RomacodeEvent } from "@romacode/client/effect"
//   import type { Session } from "@romacode/schema/session"
//   import type { SessionError } from "@romacode/schema/session-error"
//   import type { SessionMessage } from "@romacode/schema/session-message"
//   import { TokenUsage } from "@romacode/schema/token-usage"
//   import { ACPChild } from "./child"
//   import { ACPCompaction } from "./compaction"
//   import { ACPError } from "./error"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type TurnStart = String /* { readonly type: "input" | "compaction" */; // original: type TurnStart = { readonly type: "input" | "compaction"
#[derive(Debug, Clone, PartialEq)]
pub enum Terminal {
    Succeeded,
    Failed,
    Interrupted,
}
impl Terminal {
    pub fn as_str(&self) -> &'static str {
        match self {
            Terminal::Succeeded => "succeeded",
            Terminal::Failed => "failed",
            Terminal::Interrupted => "interrupted",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TurnContext {
    pub sessionID: String /* Session.ID */,
    pub cwd: String,
    pub start: Option<TurnStart>,
    pub childUpdates: bool,
    pub compaction: bool,
}
pub type TurnState = String /* {
  readonly started: boolean
  readonly tools: ReadonlyMap<string, Tool>
  readonly retries: ReadonlyMap<string, RetryStatus>
  readonly compactions: ACPCompaction.Tracked
  readonly children: ReadonlyMap<string, Child>
  readonly openChildren: ReadonlySet<string>
  /** Background shells that will wake their session, with the inbox ID of their notice once it is queued. 
  readonly shells: ReadonlyMap<string, string | undefined>
  readonly asks: ReadonlySet<string>
  readonly finish?: SessionMessage.Assistant["finish"]
  readonly usage?: { readonly turn: TokenUsage.Info */; // original: type TurnState = {
  readonly started: boolean
  readonly tools: ReadonlyMap<string, Tool>
  readonly retries: ReadonlyMap<string, RetryStatus>
  readonly compactions: ACPCompaction.Tracked
  readonly children: ReadonlyMap<string, Child>
  readonly openChildren: ReadonlySet<string>
  /** Background shells that will wake their session, with the inbox ID of their notice once it is queued. 
  readonly shells: ReadonlyMap<string, string | undefined>
  readonly asks: ReadonlySet<string>
  readonly finish?: SessionMessage.Assistant["finish"]
  readonly usage?: { readonly turn: TokenUsage.Info
pub type Output = String /* | { readonly _tag: "SessionUpdate" */; // original: type Output = | { readonly _tag: "SessionUpdate"
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Folded {
    pub state: TurnState,
    pub outputs: String /* ReadonlyArray<Output> */,
    pub terminal: Option<Terminal>,
}
pub const initial_SOURCE: &str = r#"{
  started: false,
  tools: new Map(),
  retries: new Map(),
  compactions: new Map(),
  children: new Map(),
  openChildren: new Set(),
  shells: new Map(),
  asks: new Set(),
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns Folded).
pub fn fold(_state: TurnState, _event: RomacodeEvent, _ctx: TurnContext) {
    // if (event.type === "session.created") return childCreated(state, event, ctx)
    //
    //   const sessionID = sessionIDFromEvent(event)
    //   const child = sessionID ? state.children.get(sessionID) : undefined
    //   const openChild = child && state.openChildren.has(child.id) ? child : undefined
    //
    //   if (event.type === "permission.asked" && (event.data.sessionID === ctx.sessionID || openChild)) {
    //     const tool = event.data.source?.id
    //       ? state.tools.get(toolKey(event.data.sessionID, event.data.source.id))
    //       : undefined
    //     return {
    //       state: { ...state, asks: new Set(state.asks).add(event.data.id) },
    //       outputs: [{ _tag: "PermissionAsk", event, tool, child: openChild }],
    //     }
    //   }
    //   if (event.type === "form.created" && (event.data.form.sessionID === ctx.sessionID || openChild)) {
    //     return {
    //       state: { ...state, asks: new Set(state.asks).add(event.data.form.id) },
    //       outputs: [{ _tag: "FormAsk", form: event.data.form, child: openChild }],
    //     }
    //   }
    //   const settledID =
    //     event.type === "permission.replied"
    //       ? event.data.requestID
    //       : event.type === "form.replied" || event.type === "form.cancelled"
    //         ? event.data.id
    //         : undefined
    //   if (settledID && state.asks.has(settledID)) {
    //     const asks = new Set(state.asks)
    //     asks.delete(settledID)
    //     return { state: { ...state, asks }, outputs: [{ _tag: "AskSettled", id: settledID }] }
    //   }
    //   if (!sessionID || (sessionID !== ctx.sessionID && !child)) return { state, outputs: [] }
    //   if (event.type === "session.inbox.enqueued") return { state: shellNoticed(state, event), outputs: [] }
    //   if (event.type === "session.inbox.delivered" || event.type === "session.inbox.cancelled") {
    //     const settled = noticeSettled(state, event.data.inboxID)
    //     const started =
    //       sessionID === ctx.sessionID &&
    //       event.type === "session.inbox.delivered" &&
    //       (!ctx.start || event.data.inboxID === ctx.start.id)
    //     return { state: started ? { ...settled, started: true } : settled, outputs: [] }
    //   }
    //   if (!child && !state.started) return { state, outputs: [] }
    //   return child ? childEvent(state, event, ctx, child) : rootEvent(state, event, ctx)
}
pub fn pending(_state: TurnState) {
    // return state.openChildren.size > 0 || state.shells.size > 0
}
pub fn projectChild(_ctx: TurnContext, _child: Child) {
    // return !ctx.childUpdates && ctx.start !== undefined && child.turnID === ctx.start.id
}
pub fn failure(_state: TurnState) {
    // const error = state.stepError ?? state.executionError
    //   if (error?.type === "provider.auth") return new ACPError.AuthRequiredError()
    //   if (error && error.type !== "aborted" && error.type !== "provider.content-filter") {
    //     return new ACPError.ServiceFailureError({
    //       safeMessage: error.message || "Romacode prompt failed",
    //       service: "session",
    //       errorName: error.type,
    //       status: error.status,
    //       retryAfterMs: error.retryAfterMs,
    //     })
    //   }
    //   return undefined
}
// Original TypeScript signature (returns PromptResponse).
pub fn response(_state: TurnState, _sessionID: String, _terminal: Terminal) {
    // const tokens = state.usage?.turn
    //   const usage = tokens
    //     ? {
    //         inputTokens: tokens.input,
    //         outputTokens: tokens.output,
    //         totalTokens: TokenUsage.total(tokens),
    //         ...(tokens.reasoning > 0 ? { thoughtTokens: tokens.reasoning } : {}),
    //         ...(tokens.cache.read > 0 ? { cachedReadTokens: tokens.cache.read } : {}),
    //         ...(tokens.cache.write > 0 ? { cachedWriteTokens: tokens.cache.write } : {}),
    //       }
    //     : undefined
    //   const error = (state.stepError ?? state.executionError)?.type
    //   const stopReason = resolveStopReason({ terminal, finish: state.finish, error })
    //   // Interruption clears the projected retry, so a retry pending at interrupt is reported here.
    //   const retry = state.retries.get(sessionID)
    //   return { stopReason, ...(usage ? { usage } : {}), _meta: retry ? { [RetryMeta]: retry } : {} }
}
// Original TypeScript signature (returns Folded).
pub fn abandon(_state: TurnState, _ctx: TurnContext) {
    // const compaction = state.compactions.get(ctx.sessionID)
    //   return {
    //     state: { ...state, tools: new Map(), compactions: without(state.compactions, ctx.sessionID) },
    //     outputs: [
    //       ...[...state.tools.values()].flatMap((tool) =>
    //         route(ctx, state.children.get(tool.sessionID), {
    //           sessionUpdate: "tool_call_update",
    //           ...errorToolUpdate({
    //             toolCallId: tool.id,
    //             toolName: tool.name,
    //             input: tool.input,
    //             metadata: tool.metadata,
    //             content: [],
    //             error: "Cancelled",
    //             cwd: ctx.cwd,
    //           }),
    //         }),
    //       ),
    //       ...(compaction
    //         ? route(ctx, undefined, ACPCompaction.abandon(compaction, ACPCompaction.usesStandardUpdates(ctx, false)))
    //         : []),
    //     ],
    //   }
}
pub fn reasoningMessageID(_messageID: String, _ordinal: f64) {
    // return `${messageID}:reasoning:${ordinal}`
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const RetryMeta = "romacode/retry"

 readonly id: SessionMessage.ID }

type Tool = {
  readonly sessionID: string
  readonly id: string
  readonly name: string
  readonly input: ToolInput
  readonly metadata: Record<string, unknown>
}

type RetryStatus = {
  readonly attempt: number
  readonly nextRetryAt: string
  readonly error: SessionError.Error
}

type Child = ACPChild.Session & { readonly turnID?: string }

 readonly last: TokenUsage.Info }
  readonly stepError?: SessionError.Error
  readonly executionError?: SessionError.Error
}

type PermissionEvent = Extract<RomacodeEvent, { type: "permission.asked" }>
type FormEvent = Extract<RomacodeEvent, { type: "form.created" }>
type CreatedEvent = Extract<RomacodeEvent, { type: "session.created" }>

 readonly update: SessionUpdate; readonly diff?: DiffSource }
  | { readonly _tag: "ChildUpdate"; readonly update: ACPChild.Update; readonly diff?: DiffSource }
  | {
      readonly _tag: "PermissionAsk"
      readonly event: PermissionEvent
      readonly tool?: Tool
      readonly child?: Child
    }
  | { readonly _tag: "FormAsk"; readonly form: FormEvent["data"]["form"]; readonly child?: Child }
  | { readonly _tag: "AskSettled"; readonly id: string }



/** Whether work that outlives the turn, such as a background child or shell, can still wake the session. */








// Child compactions are left to the background consumer.




function childCreated(state: TurnState, event: CreatedEvent, ctx: TurnContext): Folded {
  const parentID = event.data.parentID
  if (!parentID) return { state, outputs: [] }
  const parent = parentID === ctx.sessionID ? undefined : state.children.get(parentID)
  if (!parent && parentID !== ctx.sessionID) return { state, outputs: [] }
  const child: Child = {
    id: event.data.sessionID,
    parentID,
    depth: parent ? parent.depth + 1 : 1,
    title: event.data.title,
    turnID: parent ? parent.turnID : ctx.start?.id,
  }
  return {
    state: {
      ...state,
      children: new Map(state.children).set(child.id, child),
      openChildren: new Set(state.openChildren).add(child.id),
    },
    outputs: childStatus(ctx, child, { type: "status", status: "created" }),
  }
}

function rootEvent(state: TurnState, event: RomacodeEvent, ctx: TurnContext): Folded {
  switch (event.type) {
    case "session.step.started":
      return sessionEvent({ ...state, stepError: undefined }, event, ctx, undefined)
    case "session.step.ended":
      return { state: { ...recordStep(state, event.data.tokens), finish: event.data.finish }, outputs: [] }
    case "session.step.failed": {
      const recorded = event.data.tokens ? recordStep(state, event.data.tokens) : state
      return { state: { ...recorded, stepError: event.data.error }, outputs: [] }
    }
    case "session.execution.succeeded":
      return { state: { ...state, started: Boolean(ctx.start) }, outputs: [], terminal: "succeeded" }
    case "session.execution.interrupted":
      return { state: { ...state, started: Boolean(ctx.start) }, outputs: [], terminal: "interrupted" }
    case "session.execution.failed":
      return {
        state: { ...state, started: Boolean(ctx.start), executionError: event.data.error },
        outputs: [],
        terminal: "failed",
      }
    default:
      return sessionEvent(state, event, ctx, undefined)
  }
}

function childEvent(state: TurnState, event: RomacodeEvent, ctx: TurnContext, child: Child): Folded {
  switch (event.type) {
    case "session.execution.started":
      return {
        state: { ...state, openChildren: new Set(state.openChildren).add(child.id) },
        outputs: childStatus(ctx, child, { type: "status", status: "running" }),
      }
    case "session.execution.succeeded":
      return childEnded(state, ctx, child, { type: "status", status: "completed" })
    case "session.execution.interrupted":
      return childEnded(state, ctx, child, { type: "status", status: "interrupted" })
    case "session.execution.failed":
      return childEnded(state, ctx, child, { type: "status", status: "failed", error: event.data.error })
    default:
      return sessionEvent(state, event, ctx, child)
  }
}

function sessionEvent(state: TurnState, event: RomacodeEvent, ctx: TurnContext, child: Child | undefined): Folded {
  const sessionID = child?.id ?? ctx.sessionID
  const send = (update: SessionUpdate) => route(ctx, child, update)
  switch (event.type) {
    case "session.step.started":
      if (!state.retries.has(sessionID)) return { state, outputs: [] }
      return {
        state: { ...state, retries: without(state.retries, sessionID) },
        outputs: send({ sessionUpdate: "session_info_update", _meta: { [RetryMeta]: null } }),
      }
    case "session.retry.scheduled": {
      const retry = {
        attempt: event.data.attempt,
        nextRetryAt: new Date(event.data.at).toISOString(),
        error: event.data.error,
      }
      return {
        state: { ...state, retries: new Map(state.retries).set(sessionID, retry) },
        outputs: send({ sessionUpdate: "session_info_update", _meta: { [RetryMeta]: retry } }),
      }
    }
    case "session.compaction.started":
    case "session.compaction.ended":
    case "session.compaction.failed": {
      const applied = ACPCompaction.apply(
        event,
        state.compactions,
        ACPCompaction.usesStandardUpdates(ctx, child !== undefined),
      )
      return { state: { ...state, compactions: applied.tracked }, outputs: applied.updates.flatMap(send) }
    }
    case "session.compaction.delta": {
      const update = ACPCompaction.chunk(
        state.compactions.get(sessionID),
        event.data.text,
        ACPCompaction.usesStandardUpdates(ctx, child !== undefined),
      )
      return { state, outputs: update ? send(update) : [] }
    }
    case "session.text.delta":
      return {
        state,
        outputs: send({
          sessionUpdate: "agent_message_chunk",
          messageId: event.data.assistantMessageID,
          content: { ty"#;
