//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/provider/claude-agent/claude/sessions.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Options, SDKMessage } from "@anthropic-ai/claude-agent-sdk"
//   import type {
//   import { Effect, Fiber, Semaphore } from "effect"
//   import { ClaudeIO } from "./io.js"
//   import { ClaudeProbe } from "./probe.js"
//   import type { ClaudeStatus } from "./status.js"
//   import { ClaudeQueryOptions } from "./query-options.js"
//   import { ClaudeSession } from "./session.js"
//   import { SessionRecord } from "../sync/record.js"
//   import { Checkpoints } from "../sync/checkpoints.js"
//   import { SyncDecision } from "../sync/decide.js"
//   import { CatchUp } from "../sync/catch-up.js"
//   import { ConvertToClaudeMessage } from "../language-model/convert-to-claude-message.js"
//   import { PendingTools } from "../tools/pending.js"
//   import { ToolNames } from "../tools/names.js"
//   import { ToolResult } from "../tools/result.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const HANDOVER_MS_SOURCE: &str = r#"10_000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const IDLE_MS_SOURCE: &str = r#"5 * 60_000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Request {
    pub sessionID: Option<String>,
    pub sourceID: Option<String>,
    pub model: String,
    pub effort: Option<String /* Options["effort"] */>,
    pub maxOutputTokens: Option<f64>,
    pub connection: Option<String /* Readonly<Record<string, string>> */>,
    pub system: String /* NonNullable<Options["systemPrompt"]> */,
    pub prompt: LanguageModelV3Prompt,
    pub tools: Vec<String /* readonly LanguageModelV3FunctionTool */>,
    pub emit: String /* (message: SDKMessage) => void */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub run: String /* (request: Request) => Effect.Effect<void, Error> */,
    pub idle: String /* (sessionID: string) => Effect.Effect<void> */,
    pub retire: String /* (sessionID: string) => Effect.Effect<void> */,
    pub remove: String /* (sessionID: string) => Effect.Effect<void> */,
}
pub fn registry() {
    // const entries = new Map<string, Entry>()
    //   // Side calls share startup/draining with chat, but are tracked only until their request ends.
    //   const temporary = new Set<Entry>()
    //   let owners = 0
    //   let handover: Fiber.Fiber<void, never> | undefined
    //
    //   const interrupt = Effect.fn("ClaudeSessions.interrupt")(function* (entry: Entry) {
    //     const process = entry.process
    //     if (!process) return
    //     yield* attempt(() => process.session.interrupt())
    //     process.pending.clear()
    //     process.waiting = undefined
    //   }, Effect.uninterruptible)
    //
    //   const stop = Effect.fn("ClaudeSessions.stop")(function* (entry: Entry) {
    //     const process = entry.process
    //     if (!process) return
    //     yield* attempt(() => process.session.stop()).pipe(
    //       Effect.ensuring(
    //         Effect.sync(() => {
    //           process.pending.clear()
    //           entry.process = undefined
    //         }),
    //       ),
    //     )
    //   }, Effect.uninterruptible)
    //
    //   const armIdle = Effect.fn("ClaudeSessions.armIdle")(function* (entry: Entry, delay: number = IDLE_MS) {
    //     if (entry.idle) yield* Fiber.interrupt(entry.idle)
    //     entry.idle = yield* Effect.sleep(delay).pipe(
    //       Effect.andThen(entry.lock.withPermit(stop(entry))),
    //       Effect.catch((error) => Effect.logWarning(error)),
    //       Effect.forkDetach,
    //     )
    //   })
    //
    //   const closeEntry = Effect.fn("ClaudeSessions.closeEntry")(function* (entry: Entry) {
    //     if (entry.active) yield* Fiber.interrupt(entry.active)
    //     // The active turn's finalizer can install a new idle timer.
    //     if (entry.idle) yield* Fiber.interrupt(entry.idle)
    //     yield* entry.lock.withPermit(stop(entry)).pipe(Effect.catch((error) => Effect.logWarning(error)))
    //   })
    //
    //   const closeEntries = Effect.fn("ClaudeSessions.closeEntries")(function* () {
    //     for (const entry of [...entries.values(), ...temporary]) yield* closeEntry(entry)
    //     entries.clear()
    //   })
    //
    //   const cancelHandover = Effect.fn("ClaudeSessions.cancelHandover")(function* () {
    //     if (!handover) return
    //     yield* Fiber.interrupt(handover)
    //     handover = undefined
    //   })
    //
    //   const close = Effect.fn("ClaudeSessions.close")(function* () {
    //     yield* cancelHandover()
    //     yield* closeEntries()
    //   })
    //
    //   const attach = Effect.fn("ClaudeSessions.attach")(function* (input: {
    // // ... (truncated 82 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"interface LiveProcess {
  readonly session: ClaudeSession.Interface
  readonly pending: PendingTools.Interface
  model: string
  effort?: Options["effort"]
  // Settings that need a new process to change. Model and effort change on the running one.
  readonly launch: string
  waiting?: string[]
}

interface ToolContinuation {
  readonly end: number
  readonly results: Array<{ id: string; result: ToolResult.Result }>
}

interface Entry {
  readonly lock: Semaphore.Semaphore
  process?: LiveProcess
  record?: SessionRecord.Record
  configDir?: string
  idle?: Fiber.Fiber<void, never>
  active?: Fiber.Fiber<unknown, unknown>
}

const part of message.message.content) {
            if (part.type === "text") {
              reply.push({ type: "text", text: part.text })
              continue
            }
            if (part.type !== "tool_use") continue
            const name = ToolNames.original(part.name, request.tools)
            if (!name && part.name.startsWith(ToolNames.PREFIX)) {
              // A tool removed after this process started is still on its tool server; answer here so the turn goes on.
              live.pending.expect(part.id, part.name)
              live.pending.resolve(part.id, {
                mcp: { isError: true, content: [{ type: "text", text: "This tool is no longer available." }] },
                replacement: undefined,
              })
            }
            if (!name) continue
            live.pending.expect(part.id, part.name)
            waiting.push(part.id)
            reply.push({ type: "tool-call", toolCallId: part.id, toolName: name, input: part.input })
          }
        }
        if (message.type === "user" && message.uuid && Array.isArray(message.message.content)) {
          for (const part of message.message.content) {
            if (part.type === "tool_result") toolMessages.set(part.tool_use_id, message.uuid)
          }
        }
        request.emit(message)
      }

      let completed = false
      let interrupted = false
      let started = false
      let parked = false
      const step = Effect.gen(function* () {
        if (!continuation) session.begin(content, userID)
        if (continuation) {
          if (userID !== undefined) session.addUser(content, userID)
          for (const item of continuation.results) {
            live.pending.resolve(item.id, item.result)
          }
        }
        started = true
        const outcome = yield* attempt(() => session.readStep(emit, request.tools))
        parked = outcome === "tools"
        completed = true
        live.waiting = parked ? waiting : undefined
      })

      // A tool boundary ends only the Romacode step; the Claude turn waits for the results. Anything else interrupts and drains it.
      const interruptUnlessParked = Effect.gen(function* () {
        if (parked) return
        yield* interrupt(entry).pipe(Effect.orDie)
      })

      const saveRecord = Effect.gen(function* () {
        if (!request.sessionID || !session.persisted || !started) return
        const history =
          completed || interrupted
            ? Checkpoints.build({
                prompt: request.prompt,
                previous: entry.record,
                userID,
                reply: completed ? reply : [],
                messageID: completed ? messageID : undefined,
                toolMessages,
              })
            : undefined
        entry.record = { claudeSessionID: session.id, history, interrupted: interrupted && !completed }
        yield* records.set(request.sessionID, entry.record, request.connection?.CLAUDE_CONFIG_DIR)
      })

      yield* step.pipe(
        Effect.onInterrupt(() =>
          Effect.sync(() => {
            interrupted = true
          }),
        ),
        Effect.ensuring(interruptUnlessParked),
        Effect.ensuring(saveRecord),
      )
    })

    const release = Effect.fn("ClaudeSessions.release")(function* (entry: Entry, request: Request) {
      entry.active = undefined
      if (!request.sessionID) {
        yield* stop(entry).pipe(Effect.catch((error) => Effect.logWarning(error)))
        const sessionID = entry.record?.claudeSessionID
        if (sessionID)
          yield* attempt(() => input.io.remove(sessionID, request.connection?.CLAUDE_CONFIG_DIR)).pipe(
            Effect.catch((error) => Effect.logWarning(error)),
          )
        temporary.delete(entry)
        return
      }
      // A turn waiting for tool results is still busy. Subagents, permission prompts and questions can take longer
      // than IDLE_MS, so idle() starts the timer once Romacode stops running the session.
      if (entry.process?.waiting) return
      yield* armIdle(entry)
    })

    const branch = Effect.fn("ClaudeSessions.branch")(function* (
      entry: Entry,
      request: Request,
      source?: SessionRecord.Record,
    ) {
      const boundary = SyncDecision.boundary(request.prompt, source)
      if (!source || !boundary) return 0
      const fork = yield* attempt(() =>
        input.io.fork(source.claudeSessionID, boundary.messageID, request.connection?.CLAUDE_CONFIG_DIR),
      )
      if (!fork) return 0
      const history = boundary.history.map((checkpoint) => ({
        hash: checkpoint.hash,
        claudeMessageID: checkpoint.claudeMessageID ? fork.messages.get(checkpoint.claudeMessageID) : undefined,
      }))
      entry.record = { claudeSessionID: fork.sessionID, history }
      return boundary.start
    }, Effect.uninterruptible)

    const snapshot = Effect.fn("ClaudeSessions.snapshot")(function* (entry: Entry, request: Request) {
      const sourceID = request.sourceID
      if (!sourceID) return 0
      const source = entries.get(sourceID)
      const copy = Effect.gen(function* () {
        const configDir = request.connection?.CLAUDE_CONFIG_DIR
        const record =
          source?.record && source.configDir === configDir ? source.record : yield* records.get(sourceID, configDir)
        return yield* branch(entry, requ"#;
