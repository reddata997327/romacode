//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/stream-v2.subagent.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type {
//   import { Locale } from "../util/locale"
//   import { createFragmentReconciler, fragmentRef, type FragmentReconciler } from "./stream-v2.fragment"
//   import { toolImageCommits, userImageCommits } from "./stream-v2.image"
//   import type {
//   import { canonicalToolName, normalizeTool, toolOutputText, toolView } from "./tool"
//   import { toolDisplayContent } from "../util/tool-display"
//   import { isRecord } from "../util/record"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns StreamCommit).
pub fn toolCommit(_input: SessionMessageAssistantTool, _messageID: String, _phase: String /* "start" | "progress" | "final" */, _value: String, _directory: String, _version___0: String) {
    // const part = normalizeTool(input)
    //   const status = part.state.status
    //   const output = status === "streaming" ? "" : toolOutputText(part.name, toolDisplayContent(part.state))
    //   const partial = status === "error" && phase === "progress" && value !== undefined
    //   const text =
    //     status === "running" || partial
    //       ? (value ?? (part.name === "subagent" ? "running subagent" : `running ${part.name}`))
    //       : status === "completed"
    //         ? (value ?? output)
    //         : status === "error"
    //           ? part.state.error.message
    //           : ""
    //   return {
    //     kind: "tool",
    //     source: "tool",
    //     text,
    //     phase,
    //     messageID,
    //     partID: `prt_${part.id}${version > 0 ? `:snapshot:${version}` : ""}`,
    //     tool: part.name,
    //     directory,
    //     part,
    //     toolState: status === "error" && !partial ? "error" : status === "completed" ? "completed" : "running",
    //     toolError: status === "error" && !partial ? part.state.error.message : undefined,
    //   }
}
pub fn toolFinalPhase(_part: SessionMessageAssistantTool) {
    // const tool = normalizeTool(part)
    //   if (tool.state.status !== "completed") return "final" as const
    //   return toolView(tool.name).output && toolOutputText(tool.name, tool.state.content)
    //     ? ("progress" as const)
    //     : ("final" as const)
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SubagentTrackerInput {
    pub sessionID: String,
    pub thinking: bool,
    pub directory: Option<String>,
    pub signal: AbortSignal,
    pub emit: String /* () => void */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SubagentTracker {
    pub sdk: RomacodeClient,
    pub messages: Vec<SessionMessageInfo>,
    pub active: String /* Record<string, unknown> */,
    pub signal: Option<AbortSignal>,
    pub reconnect: Option<bool>,
}
// Original TypeScript signature (returns SubagentTracker).
pub fn createSubagentTracker(_input: SubagentTrackerInput) {
    // const children = new Map<string, ChildState>()
    //   // Live subagent tool calls in the parent, so tool.success metadata
    //   // can be joined with the call's input metadata.
    //   const pendingCalls = new Map<string, Record<string, unknown>>()
    //   // Recently resolved non-family sessions. Retention is bounded so unrelated
    //   // process activity cannot grow tracker state for the lifetime of the TUI.
    //   const checked = new Set<string>()
    //   // Foreign events buffered while a session.get discovery is in flight, so a
    //   // fast child (including its settled event) is not lost mid-discovery.
    //   const pendingEvents = new Map<string, V2Event[]>()
    //   const hydrationEvents = new Map<string, V2Event[]>()
    //   const hydrationOverflow = new Set<string>()
    //   const hydrations = new Map<string, Promise<void>>()
    //   const blockerEvents = new Map<string, V2Event[]>()
    //   const blockerHydrations = new Map<string, Promise<void>>()
    //   const blockerRetryTimers = new Map<string, ReturnType<typeof setTimeout>>()
    //   const blockerRetryAttempts = new Map<string, number>()
    //   const discoveryJobs = new Map<string, DiscoveryJob>()
    //   const discoveryQueue: DiscoveryJob[] = []
    //   let activeDiscoveries = 0
    //   let selected: string | undefined
    //   let blockerEpoch = 0
    //   let closed = false
    //   const active = (signal = input.signal) => !closed && !input.signal.aborted && !signal.aborted
    //   const admitChild = (sessionID: string): ChildState | undefined => {
    //     const existing = children.get(sessionID)
    //     if (!existing && children.size >= FAMILY_LIST_LIMIT) return
    //     const child: ChildState = existing ?? {
    //       sessionID,
    //       label: FALLBACK_LABEL,
    //       description: "",
    //       status: "running",
    //       lastUpdatedAt: 0,
    //       frames: [],
    //       fragments: createFragmentReconciler(),
    //       tools: new Map(),
    //       toolSources: new Map(),
    //       finishedTools: new Set(),
    //       permissions: [],
    //       forms: [],
    //       messageIDs: new Set(),
    //       prompts: new Map(),
    //       hydrated: false,
    //       detailStale: false,
    //       blockersHydrated: false,
    //     }
    //     if (!existing) children.set(sessionID, child)
    //     // Adopting a child while its session.get discovery is still in flight:
    //     // drain the buffered events now. They arrived before whatever the caller
    //     // applies next, so replaying them first preserves bus order, and the
    //     // resolved discovery can no longer replay stale events (e.g. step.started)
    //     // after a terminal settled event was applied directly.
    //     const buffered = pendingEvents.get(sessionID)
    //     if (buffered) {
    //       pendingEvents.delete(sessionID)
    //       for (const event of buffered) reduce(child, event)
    //     }
    //     return child
    //   }
    //
    // // ... (truncated 813 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Current-native subagent (child Session) tracking for the mini transport.
//
// Discovers child Sessions of the active parent from four current sources:
//   1. projected subagent tool output (`metadata.sessionID`) during hydration
//   2. the current session list filtered by `parentID` during hydration
//   3. the process-local active-session map during hydration
//   4. live events from unknown sessions whose `parentID` matches the parent
//
// Tracks one footer tab per child and a detail transcript for the selected
// child, reduced from the same current live event stream the parent uses.
// Detail transcripts rebuild from projected messages on discovery, selection,
// and reconnect, then continue from live deltas using the same
// projected-prefix dedup the parent transport uses.
//
// Per-child interruption uses `v2.session.interrupt(childID)`.








const CHILD_MESSAGE_LIMIT = 80
const CHILD_FRAME_LIMIT = 80
const CHILD_EVENT_BUFFER_LIMIT = 64
const FAMILY_LIST_LIMIT = 100
const FAMILY_DISCOVERY_CONCURRENCY = 8
const BLOCKER_RETRY_INITIAL_MS = 50
const BLOCKER_RETRY_MAX_MS = 2_000
const FALLBACK_LABEL = "Subagent"

type V2Event = EventSubscribeOutput





type Frame = {
  key: string
  commit: StreamCommit
}

type ToolTrack = {
  part: SessionMessageAssistantTool
}

type ChildState = {
  sessionID: string
  label: string
  description: string
  status: FooterSubagentTab["status"]
  title?: string
  lastUpdatedAt: number
  frames: Frame[]
  fragments: FragmentReconciler
  tools: Map<string, ToolTrack>
  toolSources: Map<string, SessionMessageAssistantTool>
  finishedTools: Set<string>
  permissions: MiniPermissionRequest[]
  forms: MiniFormRequest[]
  messageIDs: Set<string>
  prompts: Map<string, Pick<SessionMessageUser, "text" | "files">>
  hydrated: boolean
  detailStale: boolean
  blockersHydrated: boolean
}

type DiscoveryJob = {
  sdk: RomacodeClient
  sessionID: string
  signal: AbortSignal
  task: Promise<void>
  resolve: () => void
}

function record(value: unknown): Record<string, unknown> | undefined {
  return isRecord(value) ? value : undefined
}

function text(value: unknown): string | undefined {
  if (typeof value !== "string") return undefined
  const next = value.trim()
  return next || undefined
}

function sourceKey(messageID: string, id: string) {
  return `${messageID}\u0000${id}`
}

function permissionTool(request: PermissionRequest, tools: Map<string, SessionMessageAssistantTool>) {
  if (request.source?.type !== "tool") return request
  const tool = tools.get(sourceKey(request.source.messageID, request.source.id))
  return tool ? { ...request, tool } : request
}

function blockerCategory(event: V2Event): "permission" | "form" | undefined {
  if (event.type === "permission.asked" || event.type === "permission.replied") return "permission"
  if (event.type === "form.created" || event.type === "form.replied" || event.type === "form.cancelled") return "form"
}

function childSessionID(metadata: Record<string, unknown> | undefined) {
  const sessionID = text(metadata?.sessionID)
  if (!sessionID || !sessionID.startsWith("ses")) return undefined
  const status = metadata?.status
  if (status !== "running" && status !== "completed") return undefined
  return { sessionID, running: status === "running" }
}

function tab(child: ChildState): FooterSubagentTab {
  return {
    sessionID: child.sessionID,
    label: child.label,
    description: child.description || child.title || "",
    status: child.status,
    title: child.title,
  }
}


      const descendants = [...children.values()]
      for (let offset = 0; offset < descendants.length; offset += FAMILY_DISCOVERY_CONCURRENCY)
        await Promise.all(
          descendants
            .slice(offset, offset + FAMILY_DISCOVERY_CONCURRENCY)
            .map((child) => hydrateBlockers(next.sdk, child, blockerHydrationEpoch, signal)),
        )
      if (!active(signal)) return
      const current = selected ? children.get(selected) : undefined
      if (current) await hydrateChild(next.sdk, current, signal)
      if (!active(signal)) return
      if (children.size > 0) input.emit()
    },
    ready: settleHydrations,
    select(sdk, sessionID) {
      selected = sessionID
      const child = sessionID ? children.get(sessionID) : undefined
      if (child && !child.hydrated) void hydrateChild(sdk, child)
      input.emit()
    },
    snapshot() {
      const tabs = [...children.values()]
        .toSorted((a, b) => {
          const active = Number(b.status === "running") - Number(a.status === "running")
          if (active !== 0) return active
          return b.lastUpdatedAt - a.lastUpdatedAt
        })
        .map(tab)
      const child = selected ? children.get(selected) : undefined
      const details: Record<string, FooterSubagentDetail> =
        child && !child.detailStale ? { [child.sessionID]: { commits: child.frames.map((item) => item.commit) } } : {}
      return {
        tabs,
        details,
        permissions: [...children.values()].flatMap((item) => item.permissions),
        forms: [...children.values()].flatMap((item) => item.forms),
      }
    },
    settleForm(sessionID, formID) {
      const child = children.get(sessionID)
      if (!child) return
      child.forms = child.forms.filter((item) => item.id !== formID)
      input.emit()
    },
    close() {
      closed = true
      resetBlockerHydration()
      for (const job of discoveryQueue.splice(0)) {
        if (discoveryJobs.get(job.sessionID) === job) discoveryJobs.delete(job.sessionID)
        job.resolve()
      }
      hydrationEvents.clear()
      hydrationOverflow.clear()
      pendingEvents.clear()
    },
  }
}"#;
