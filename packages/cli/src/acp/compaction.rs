//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/acp/compaction.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { SessionUpdate } from "@agentclientprotocol/sdk"
//   import type { RomacodeEvent } from "@romacode/client/effect"
//   import type { SessionError } from "@romacode/schema/session-error"
//   import { SessionMessage } from "@romacode/schema/session-message"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Tracked = String /* ReadonlyMap<string, Started> */; // original: type Tracked = ReadonlyMap<string, Started>
pub fn usesStandardUpdates(_ctx: String /* { readonly compaction: boolean; readonly childUpdates: boolean } */, _child: bool) {
    // return ctx.compaction && (!child || ctx.childUpdates)
}
pub fn apply(_event: LifecycleEvent, _tracked: Tracked, _standardUpdates: bool) {
    // const sessionID = event.data.sessionID
    //   if (event.type === "session.compaction.started") {
    //     const started = open(event)
    //     return { tracked: new Map(tracked).set(sessionID, started), updates: [update(started, standardUpdates)] }
    //   }
    //   const current = tracked.get(sessionID)
    //   const remaining = new Map(tracked)
    //   remaining.delete(sessionID)
    //   if (event.type === "session.compaction.ended") {
    //     if (!current) return { tracked: remaining, updates: [] }
    //     const completed: Compaction = {
    //       ...current,
    //       status: "completed",
    //       reason: event.data.reason,
    //       summary: event.data.text,
    //     }
    //     return { tracked: remaining, updates: [update(completed, standardUpdates)] }
    //   }
    //   // Auto compaction can fail without a started event; open it first for standard clients.
    //   const started = current ?? open(event)
    //   const failed: Compaction = { ...started, status: "failed", reason: event.data.reason, error: event.data.error }
    //   return {
    //     tracked: remaining,
    //     updates: [
    //       ...(current || !standardUpdates ? [] : [update(started, standardUpdates)]),
    //       update(failed, standardUpdates),
    //     ],
    //   }
}
// Original TypeScript signature (returns SessionUpdate | undefined).
pub fn chunk(_started: Started, _text: String, _standardUpdates: bool) {
    // if (!started || !standardUpdates) return undefined
    //   return { sessionUpdate: "compaction_summary_chunk", compactionId: started.messageId, content: { type: "text", text } }
}
pub fn abandon(_started: Started, _standardUpdates: bool) {
    // return update(
    //     { ...started, status: "failed", error: { type: "aborted", message: "Compaction cancelled" } },
    //     standardUpdates,
    //   )
}
pub fn replay(_message: String /* Extract<SessionMessage.Info */, ___type___compaction____: String, _standardUpdates: bool) {
    // if (message.status === "running") return undefined
    //   const base = { messageId: message.id, reason: message.reason }
    //   return update(
    //     message.status === "failed"
    //       ? { ...base, status: "failed", error: message.error }
    //       : { ...base, status: "completed", summary: message.summary },
    //     standardUpdates,
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const MarkerMeta = "romacode/compaction"

type Started = { readonly status: "started"; readonly messageId: string; readonly reason: "auto" | "manual" }

type Compaction =
  | Started
  | {
      readonly status: "completed"
      readonly messageId: string
      readonly reason: "auto" | "manual"
      readonly summary: string
    }
  | {
      readonly status: "failed"
      readonly messageId: string
      readonly reason: "auto" | "manual"
      readonly error: SessionError.Error
    }

type LifecycleEvent = Extract<
  RomacodeEvent,
  { readonly type: "session.compaction.started" | "session.compaction.ended" | "session.compaction.failed" }
>
type OpeningEvent = Extract<
  LifecycleEvent,
  { readonly type: "session.compaction.started" | "session.compaction.failed" }
>

const Cancelled = new Set(["aborted", "compaction.interrupted"])

// Without child updates, a child's standard update would read as the parent's own.








// Nothing on this connection would settle a replayed running compaction.


// Matches core's compaction message ID, so live and replayed compactions line up.
function open(event: OpeningEvent): Started {
  return {
    status: "started",
    messageId: event.data.inputID ?? SessionMessage.ID.fromEvent(event.id),
    reason: event.data.reason,
  }
}

function update(compaction: Compaction, standardUpdates: boolean): SessionUpdate {
  if (!standardUpdates) {
    const marker = {
      status: compaction.status,
      messageId: compaction.messageId,
      reason: compaction.reason,
      ...(compaction.status === "failed" ? { error: compaction.error } : {}),
    }
    return { sessionUpdate: "session_info_update", _meta: { [MarkerMeta]: marker } }
  }
  const compactionId = compaction.messageId
  if (compaction.status === "started")
    return { sessionUpdate: "compaction_update", compactionId, status: "in_progress" }
  if (compaction.status === "completed") {
    const summary = compaction.summary ? [{ type: "text" as const, text: compaction.summary }] : null
    return { sessionUpdate: "compaction_update", compactionId, status: "completed", summary }
  }
  if (Cancelled.has(compaction.error.type))
    return { sessionUpdate: "compaction_update", compactionId, status: "cancelled", summary: null }
  return {
    sessionUpdate: "compaction_update",
    compactionId,
    status: "failed",
    summary: null,
    error: displayError(compaction.error),
  }
}

// Core reports a defect as `compaction.failed` with a multi-line pretty-printed cause.
function displayError(error: SessionError.Error) {
  if (!error.message || (error.type === "compaction.failed" && error.message.includes("\n"))) return "Compaction failed"
  return error.message
}"#;
