//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/stream-v2.transport.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type {
//   import { ClientError } from "@romacode/client/promise"
//   import { Event } from "@romacode/schema/event"
//   import { SessionMessage } from "@romacode/schema/session-message"
//   import { blockerStatus, pickBlockerView } from "./session-data"
//   import { writeSessionOutput } from "./stream"
//   import { createFragmentReconciler, fragmentRef, type FragmentReconciler } from "./stream-v2.fragment"
//   import { toolImageCommits, userImageCommits, type ImageCommit } from "./stream-v2.image"
//   import { messagePrompt } from "./session.shared"
//   import { createSubagentTracker, toolCommit, toolFinalPhase } from "./stream-v2.subagent"
//   import { normalizeTool, toolOutputText } from "./tool"
//   import { toolDisplayContent } from "../util/tool-display"
//   import type {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionTurnInput {
    pub agent: String,
    pub model: String /* RunInput["model"] */,
    pub variant: String,
    pub prompt: RunPrompt,
    pub files: Vec<RunFilePart>,
    pub includeFiles: bool,
    pub signal: Option<AbortSignal>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionResizeReplayInput {
    pub localRows: Vec<String /* () => LocalReplayRow */>,
    pub reset: String /* () => Promise<void> */,
}
pub type SessionTransport = String; // original interface had only unsupported members
// Original TypeScript signature (returns string).
pub fn formatUnknownError(_error: String) {
    // if (typeof error === "string") return error
    //   if (error instanceof Error) return error.message || error.name
    //   if (error && typeof error === "object") {
    //     const message = "message" in error ? error.message : undefined
    //     if (typeof message === "string" && message.trim()) return message
    //     const tag = "_tag" in error ? error._tag : undefined
    //     if (typeof tag === "string" && tag.trim()) return tag
    //   }
    //   return "unknown error"
}
// Original TypeScript signature (async in the original, returns Promise<SessionTransport>).
pub fn createSessionTransport(_input: StreamInput) {
    // const controller = new AbortController()
    //   let sdk = input.sdk
    //   let generation = 0
    //   let activeAttempt: Attempt | undefined
    //   let settlementClient: RomacodeClient | undefined
    //   input.signal?.addEventListener("abort", () => controller.abort(), { once: true })
    //   const state: State = {
    //     permissions: [],
    //     forms: [],
    //     globalForms: [],
    //     view: { type: "prompt" },
    //     messageIDs: new Set(),
    //     promotedMessages: new Set(),
    //     imageIDs: new Set(),
    //     fragments: createFragmentReconciler(),
    //     tools: new Map(),
    //     toolSources: new Map(),
    //     finishedTools: new Set(),
    //     toolMessages: new Set(),
    //     quietText: new Map(),
    //     skillMessages: new Set(),
    //     shellCommands: new Map(),
    //     shellStarted: new Set(),
    //     shellEnded: new Set(),
    //     connected: false,
    //     closed: false,
    //     initial: true,
    //     rootActive: false,
    //     executionEpoch: 0,
    //     errors: new Set(),
    //     pending: new Map(),
    //     admitted: new Set(),
    //     stepModel: undefined,
    //   }
    //   let readyResolve!: () => void
    //   let readyReject!: (error: unknown) => void
    //   const ready = new Promise<void>((resolve, reject) => {
    //     readyResolve = resolve
    //     readyReject = reject
    //   })
    //   const abortReady = () => readyReject(new Error("Mini closed before the event stream connected"))
    //   controller.signal.addEventListener("abort", abortReady, { once: true })
    //   const offFooterClose = input.footer.onClose(() => controller.abort())
    //   const waitUntilConnected = async (signal?: AbortSignal) => {
    //     const abort = signal ? AbortSignal.any([signal, controller.signal]) : controller.signal
    //     while (!state.connected) {
    //       if (state.closed || controller.signal.aborted || input.footer.isClosed || signal?.aborted)
    //         throw new Error("Event stream aborted")
    //       await wait(25, abort)
    //     }
    //   }
    //   const current = (attempt: Attempt) =>
    //     !state.closed &&
    //     !controller.signal.aborted &&
    //     !attempt.signal.aborted &&
    //     attempt.generation === generation &&
    //     attempt.client === sdk
    //
    //   const subagents = createSubagentTracker({
    //     sessionID: input.sessionID,
    // // ... (truncated 1385 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Trace = {
  write(type: string, data?: unknown): void
}

type StreamInput = {
  sdk: RomacodeClient
  reconnect?: (signal: AbortSignal) => Promise<RomacodeClient>
  onClient?: (sdk: RomacodeClient) => void
  readTextFile?: (url: string) => Promise<string>
  location?: LocationRef
  sessionID: string
  thinking: boolean
  tools?: boolean
  replay?: boolean
  replayLimit?: number
  footer: FooterApi
  onCommit?: (commit: StreamCommit) => void
  onSessionTitle?: (title: string) => void
  trace?: Trace
  signal?: AbortSignal
  onCatalogRefresh?: (signal?: AbortSignal) => unknown | Promise<unknown>
  contextLimit?: (model: NonNullable<RunInput["model"]>) => number | undefined
}

type Wait = {
  messageID: string
  failureMessageID: string
  promoted: boolean
  promotionObserved: boolean
  interrupted: boolean
  failureRendered: boolean
  terminalError?: Error
}

// One active session.shell call. The HTTP response is the completion signal;
// id correlates the live shell events once shell.started is observed, and
// abort cancels the blocking request when the user interrupts the turn.
type ShellWait = {
  eventID: string
  messageID: string
  id?: string
  resolve: () => void
  abort: () => void
}

type RunV2Event = EventSubscribeOutput
type PromptFilePart = Extract<RunPromptPart, { type: "file" }>

type Attempt = {
  client: RomacodeClient
  signal: AbortSignal
  generation: number
}

type ReplayBuffer = {
  attempt: Attempt
  events: RunV2Event[]
}

type ToolState = {
  part: SessionMessageAssistantTool
  output: string
  version: number
  started: boolean
}

type PendingPrompt = FooterQueuedPrompt & { files: SessionMessageUser["files"] }

type State = {
  permissions: MiniPermissionRequest[]
  forms: MiniFormRequest[]
  globalForms: MiniFormRequest[]
  view: FooterView
  messageIDs: Set<string>
  // Delivery can arrive before the admission response supplies the user content.
  promotedMessages: Set<string>
  imageIDs: Set<string>
  fragments: FragmentReconciler
  tools: Map<string, ToolState>
  toolSources: Map<string, SessionMessageAssistantTool>
  finishedTools: Set<string>
  toolMessages: Set<string>
  quietText: Map<string, Array<{ partID: string; text: string }>>
  skillMessages: Set<string>
  shellCommands: Map<string, string>
  shellStarted: Set<string>
  shellEnded: Set<string>
  shellWait?: ShellWait
  wait?: Wait
  connected: boolean
  closed: boolean
  initial: boolean
  rootActive: boolean
  /** Bumped on every root execution lifecycle event; guards paints against stale acks. */
  executionEpoch: number
  buffered?: ReplayBuffer
  errors: Set<string>
  pending: Map<string, PendingPrompt>
  admitted: Set<string>
  stepModel: RunInput["model"]
  activeCompaction?: string
}



function sessionID(event: RunV2Event) {
  if (event.type === "form.created") return event.data.form.sessionID
  return "sessionID" in event.data && typeof event.data.sessionID === "string" ? event.data.sessionID : undefined
}

function sameLocation(left: LocationRef | undefined, right: LocationRef | undefined) {
  return !!left && !!right && left.directory === right.directory
}

function globalForm(form: FormInfo, location: LocationRef): MiniFormRequest {
  return { ...form, location: { directory: location.directory } }
}

function errorMessage(error: { message?: string; _tag?: string }) {
  return error.message || error._tag || "Session execution failed"
}

function pendingPrompt(item: SessionInboxInfo): PendingPrompt | undefined {
  if (item.type !== "user") return undefined
  return {
    messageID: item.id,
    prompt: { messageID: item.id, ...messagePrompt(item.payload) },
    files: item.payload.files,
    delivery: item.delivery,
    ...(item.payload.skills?.length
      ? { skills: item.payload.skills.map((skill) => ({ id: skill.id, name: skill.name })) }
      : {}),
  }
}

function wait(delay: number, signal: AbortSignal) {
  return new Promise<void>((resolve) => {
    const timer = setTimeout(done, delay)
    signal.addEventListener("abort", done, { once: true })
    function done() {
      clearTimeout(timer)
      signal.removeEventListener("abort", done)
      resolve()
    }
  })
}

function nextEvent(stream: AsyncIterator<RunV2Event>, signal: AbortSignal) {
  if (signal.aborted) return Promise.reject(signal.reason ?? new Error("Event stream aborted"))
  return new Promise<IteratorResult<RunV2Event>>((resolve, reject) => {
    const abort = () => {
      signal.removeEventListener("abort", abort)
      reject(signal.reason ?? new Error("Event stream aborted"))
    }
    signal.addEventListener("abort", abort, { once: true })
    void stream.next().then(
      (next) => {
        signal.removeEventListener("abort", abort)
        resolve(next)
      },
      (error) => {
        signal.removeEventListener("abort", abort)
        reject(error)
      },
    )
  })
}

async function prepareInitialFile(file: RunFilePart, readTextFile?: StreamInput["readTextFile"]) {
  if (file.mime !== "text/plain") return { type: "file" as const, file: { uri: file.url, name: file.filename } }
  const content = file.url.startsWith("data:")
    ? Buffer.from(file.url.slice(file.url.indexOf(",") + 1), "base64").toString("utf8")
    : await (readTextFile?.(file.url) ?? Promise.reject(new Error("Local text file acquisition is unavailable")))
  return { type: "text" as const, text: `<file name="${file.filename}">\n${content}\n</file>` }
}

function promptFileMention(part: PromptFilePart) {
  if (!part.source?.text) return
  return {
    start: part.source.text.start,
    end: part.source.text.end,
    text: part.source.text.value,
  }
}

function promptFiles(next: SessionTurnInput) {
  return next.prompt.parts.flatMap((part) =>
    part.type === "file"
      ? [
          {
            uri: part.url,
            name: part.filename,
            ...(part.description === undefined ? {} : { description: part.description }),
            mention: promptFileMention(part),
          },
        ]
      : [],
  )
}

async fu"#;
