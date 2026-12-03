//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/run/noninteractive.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import { SessionMessage } from "@romacode/schema/session-message"
//   import { EOL } from "node:os"
//   import { toolOutputText, type MiniToolPart } from "@romacode/tui/mini/tool"
//   import { UI } from "./ui"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (async in the original).
pub fn runNonInteractivePrompt(_input: Input) {
    // const controller = new AbortController()
    //   const stream = input.client.event.subscribe({ signal: controller.signal })[Symbol.asyncIterator]()
    //   if ((await stream.next()).done) throw new Error("Event stream disconnected before prompt admission")
    //
    //   const messageID = SessionMessage.ID.create()
    //   const render = renderer(input)
    //   const state = {
    //     phase: "running" as "running" | "settled" | "cancelling",
    //     promoted: false,
    //     admission: undefined as Promise<{ time: { created: number } }> | undefined,
    //     failure: undefined as RunError | undefined,
    //     outcomes: [] as Outcome[],
    //     // Sessions in this run's tree that own jobs
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Input = {
  client: RomacodeClient
  sessionID: string
  location: LocationRef
  message: string
  files: { uri: string; name: string }[]
  agent?: string
  model?: ModelRef
  thinking: boolean
  format: "default" | "json"
  auto: boolean
  /** The server is private to this run, so MCP input requests in its location are this run's too. */
  standalone: boolean
  /** Aborted on SIGINT or SIGTERM: the run cancels its Session and background jobs, then returns. */
  signal: AbortSignal
  renderTool: (part: SessionMessageAssistantTool) => Promise<void>
  renderToolError: (part: SessionMessageAssistantTool) => Promise<void>
}

type Event = EventSubscribeOutput
type Job = ExperimentalJobListOutput[number]
type RunError = { type: string; message: string }
type Outcome = Pick<SessionMessageIdle, "id" | "outcome" | "error">

type Tool = {
  id: string
  timestamp: number
  name: string
  input: Record<string, JsonValue>
  raw?: string
  call?: { executed: boolean; state: SessionMessageAssistantTool["native"] }
  metadata: Record<string, JsonValue>
}

const QUESTION_CANCELLED_FEEDBACK =
  "This non-interactive run cannot ask the user questions, so the question was cancelled. Continue without an answer; make reasonable assumptions and state them."

const PERMISSION_REJECTED_FEEDBACK =
  "This non-interactive run cannot ask the user for permission, so the request was rejected. Continue without this action."

/**
 * Runs one prompt to completion:
 *
 *   admitting → running → settling → waiting for this prompt's jobs → done(exit code)
 *   any state + abort (SIGINT/SIGTERM) → cancelling → done
 */
 an execution ending in one can change background state.
    jobSessions: new Set([input.sessionID]),
    ended: deferred(),
  }

  // Subagents' asks belong to this run too; other sessions on a shared server must be left alone.
  const owned = new Map([[input.sessionID, Promise.resolve(true)]])
  const ownsSession = (sessionID: string): Promise<boolean> => {
    const known = owned.get(sessionID)
    if (known) return known
    const result = input.client.session.get({ sessionID }).then(
      (session) => (session.parentID ? ownsSession(session.parentID) : false),
      () => false,
    )
    owned.set(sessionID, result)
    return result
  }

  const replyPermission = async (request: PermissionRequest) => {
    if (!input.auto)
      UI.println(
        UI.Style.TEXT_WARNING_BOLD + "!",
        UI.Style.TEXT_NORMAL +
          `permission requested: ${request.action} (${request.resources.join(", ")}); auto-rejecting`,
      )
    await input.client.permission
      .reply({
        sessionID: request.sessionID,
        requestID: request.id,
        decision: input.auto ? "once" : "reject",
        ...(input.auto ? {} : { message: PERMISSION_REJECTED_FEEDBACK }),
      })
      .catch(() => {})
  }

  // A cancelled question lets the model continue; any other input request fails the run.
  // MCP elicitations belong to the "global" sentinel rather than a session; on a shared server they
  // may belong to another client.
  const ownsForm = (form: Pick<FormInfo, "sessionID">, location: LocationRef | undefined) =>
    form.sessionID === "global"
      ? input.standalone && location?.directory === input.location.directory
      : ownsSession(form.sessionID)

  const cancelForm = async (form: Pick<FormInfo, "id" | "sessionID" | "title" | "metadata">) => {
    const question = form.metadata?.kind === "question"
    await input.client.session.form
      .cancel(
        { sessionID: form.sessionID, formID: form.id, ...(question ? { message: QUESTION_CANCELLED_FEEDBACK } : {}) },
        // A global form is found through its location.
        ...(form.sessionID === "global"
          ? [{ headers: { "x-romacode-directory": encodeURIComponent(input.location.directory) } }]
          : []),
      )
      .catch((error) => {
        if (!formAlreadySettled(error)) throw error
      })
    if (!question)
      state.failure ??= {
        type: "unknown",
        message: `Cancelled a request for input this run cannot answer: ${form.title}`,
      }
  }

  const consume = async () => {
    while (true) {
      const next = await stream.next().catch((error) => {
        if (controller.signal.aborted) return { done: true as const, value: undefined }
        throw error
      })
      if (next.done) {
        if (controller.signal.aborted) return
        throw new Error("Event stream disconnected during prompt execution")
      }
      const event = next.value
      if (event.type === "permission.asked") {
        if (await ownsSession(event.data.sessionID)) await replyPermission(event.data)
        continue
      }
      if (event.type === "form.created") {
        if (await ownsForm(event.data.form, event.location)) await cancelForm(event.data.form)
        continue
      }
      if (!("sessionID" in event.data)) continue
      const sessionID = event.data.sessionID
      const terminal = terminalOutcome(event)
      if (state.jobSessions.has(sessionID)) {
        if (event.type === "session.execution.started" && state.phase === "cancelling")
          void input.client.session.interrupt({ sessionID }).catch(() => {})
        if (terminal) {
          state.ended.resolve()
          state.ended = deferred()
        }
      }
      if (sessionID !== input.sessionID) continue
      if (event.type === "session.inbox.delivered" && event.data.inboxID === messageID) state.promoted = true
      // A busy period that ends before this prompt is delivered leaves the prompt queued for good.
      if (terminal && !state.promoted && terminal.error) state.failure ??= terminal.error
      if (terminal && state.promoted) state.outcomes.push(terminal)
      if (state.promoted && state.phase === "running") await render.event(event)
    }
  }

  // The jobs this prompt started (older ones belong to someone else), or `[]` while one of their wakes
  // is queued or running. Work moves job → inbox → active, so reading in that order ca"#;
