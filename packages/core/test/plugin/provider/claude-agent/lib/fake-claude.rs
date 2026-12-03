//! Rust counterpart of the TypeScript module `romacode/packages/core/test/plugin/provider/claude-agent/lib/fake-claude.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { EventEmitter } from "node:events"
//   import { createInterface } from "node:readline"
//   import { PassThrough } from "node:stream"
//   import type {
//   import { Recorder } from "./recorder"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Step = String /* Startup | Input | Exchange */; // original: type Step = Startup | Input | Exchange
// Original TypeScript signature (returns Step[]).
pub fn replay(_recording: String) {
    // const steps: Step[] = []
    //   let current: Exchange | undefined
    //   for (const line of Recorder.load(recording)) {
    //     if (line.from === "sdk") {
    //       if (line.message.request?.subtype === "initialize") {
    //         steps.push(expectStartup({ recording }))
    //         current = undefined
    //         continue
    //       }
    //       current = {
    //         type: "exchange",
    //         input: line.message,
    //         replies: [],
    //         started: Promise.withResolvers<void>(),
    //         done: Promise.withResolvers<void>(),
    //       }
    //       steps.push(current)
    //       continue
    //     }
    //     if (line.from === "claude" && current) current.replies.push(line.message)
    //   }
    //   return steps
}
// Original TypeScript signature (returns Startup).
pub fn expectStartup(_input_______readonly_recording___string___readonly_hold___Promise_void____readonly_exitCode___number___readonly_account___AccountInfo__: String) {
    // const reply = Recorder.startupReply(Recorder.load(input?.recording ?? "startup"))
    //   return {
    //     type: "startup",
    //     reply: input?.account ? { ...reply, account: input.account } : reply,
    //     hold: input?.hold,
    //     exitCode: input?.exitCode,
    //     started: Promise.withResolvers<void>(),
    //     done: Promise.withResolvers<void>(),
    //   }
}
// Original TypeScript signature (returns Input).
pub fn expectTurn(_input_______readonly_recording___string___readonly_index___number___readonly_hold___Promise_void___: String) {
    // return {
    //     type: "user",
    //     replies: recordedInput(input?.recording ?? "text", "user", input?.index ?? 0),
    //     hold: input?.hold,
    //     started: Promise.withResolvers<void>(),
    //     done: Promise.withResolvers<void>(),
    //   }
}
// Original TypeScript signature (returns Input).
pub fn expectInterrupt(_input_______readonly_recording___string___readonly_hold___Promise_void____readonly_beforeResult___Promise_void___: String) {
    // return {
    //     type: "interrupt",
    //     replies: recordedInput(input?.recording ?? "text", "interrupt", 0),
    //     hold: input?.hold,
    //     beforeResult: input?.beforeResult,
    //     started: Promise.withResolvers<void>(),
    //     done: Promise.withResolvers<void>(),
    //   }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Run {
    pub args: Vec<String /* readonly string */>,
    pub env: String /* Record<string, string | undefined> */,
    pub received: Vec<String>,
    pub closed: (),
    pub exit: String /* (code: number) => Promise<void> */,
}
pub type Fake = String /* ReturnType<typeof make> */; // original: type Fake = ReturnType<typeof make>
pub fn make(_script: Vec<String /* readonly Step */>, _options: String /* { readonly probes?: boolean } */) {
    // const runs: Run[] = []
    //   const errors: string[] = []
    //   const transcripts = new Map<string, SessionMessage[]>()
    //   const forks: Array<{ source: string
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// One step of a script. Each `claude` the SDK starts takes the next steps in order.
interface Gates {
  readonly hold?: Promise<void>
  readonly started: PromiseWithResolvers<void>
  readonly done: PromiseWithResolvers<void>
}

interface Startup extends Gates {
  readonly type: "startup"
  readonly reply: SDKControlInitializeResponse
  readonly exitCode?: number
}

interface Input extends Gates {
  readonly type: "user" | "interrupt"
  readonly replies: readonly any[]
  readonly beforeResult?: Promise<void>
}

interface Exchange extends Gates {
  readonly type: "exchange"
  readonly input: any
  readonly replies: any[]
  readonly beforeResult?: Promise<void>
}

// Replay the protocol exchanges of a recorded tool turn, including Claude-initiated hook/MCP requests.


// Like claude, report the SDK servers the plugin offered as connected when the recording was made without tools.
// Recordings that list servers keep their recorded status.
function connectServers(message: any, initialize: any) {
  if (message.type !== "system" || message.subtype !== "init" || message.mcp_servers.length) return message
  if (!initialize?.sdkMcpServers?.length) return message
  const servers = []
  for (const name of initialize.sdkMcpServers) servers.push({ name, status: "connected", source: "sdk" })
  return { ...message, mcp_servers: servers }
}

// Login checks are the only runs that don't stream partial messages
function isProbe(args: readonly string[]) {
  return !args.includes("--include-partial-messages")
}

// Answers the SDK's start-up request with the reply from a recording. With `hold`, the reply waits until it resolves.


// Replay one recorded user turn or interrupt, ending at the next SDK input. The cancelled recording
// deliberately splits at the interrupt: its receipt arrives before the remaining assistant events/result.
function recordedInput(recording: string, type: Input["type"], index: number) {
  const replies: any[] = []
  let found = false
  let seen = 0
  for (const line of Recorder.load(recording)) {
    if (line.from === "sdk") {
      if (found) break
      const matches = type === "user" ? line.message.type === "user" : line.message.request?.subtype === "interrupt"
      if (matches && seen++ === index) found = true
      continue
    }
    if (found && line.from === "claude") replies.push(line.message)
  }
  if (!found) throw new Error(`No ${type} ${index} in ${recording}`)
  return replies
}





function replies(step: Input, requestID?: string) {
  return step.replies.map((message) =>
    message.type === "control_response"
      ? { ...message, response: { ...message.response, request_id: requestID } }
      : message,
  )
}

// A start-up reply from a recording, answering the request with the given ID
function startupResponse(requestID: string, reply: SDKControlInitializeResponse) {
  return {
    type: "control_response",
    response: { subtype: "success", request_id: requestID, response: reply },
  }
}

// The login probe's recorded no-prompt controls by model, parsed on first use. Chat controls stay in the test's script.
let probeControls: Map<string, any> | undefined

function loadProbeControls() {
  const controls = new Map<string, any>()
  let model: string | undefined
  let control: string | undefined
  for (const line of Recorder.load("startup")) {
    if (line.from === "sdk") {
      control = line.message.request?.subtype
      if (control === "set_model") model = line.message.request.model
      continue
    }
    if (line.from === "claude" && line.message.type === "control_response" && model && control) {
      controls.set(`${model}/${control}`, line.message)
    }
  }
  return controls
}

function probeResponse(message: any, model: string | undefined) {
  probeControls ??= loadProbeControls()
  const reply = probeControls.get(`${model}/${message.request?.subtype}`)
  if (!reply) return
  return { ...reply, response: { ...reply.response, request_id: message.request_id } }
}

// One `claude` the SDK started: its flags, its environment and every message the SDK wrote to it


 boundary: string; sessionID: string; configDir?: string }> = []
  const removed: string[] = []
  let next = 0
  let completed = 0
  const probeReply = options?.probes ? Recorder.startupReply(Recorder.load("startup")) : undefined

  const spawn: NonNullable<Options["spawnClaudeCodeProcess"]> = (options) => {
    const process = new FakeProcess()
    const closed = Promise.withResolvers<void>()
    const requestIDs = new Map<string, string>()
    process.once("exit", () => closed.resolve())
    const run: Run = {
      args: options.args,
      env: options.env,
      received: [],
      closed: closed.promise,
      async exit(code) {
        process.exit(code, null)
        // Let the SDK consume stdout's end and the process exit before the next request.
        await new Promise<void>((resolve) => setImmediate(resolve))
      },
    }
    runs.push(run)
    createInterface({ input: process.stdin }).on("line", (line) => {
      const message = JSON.parse(line)
      run.received.push(message)
      void answer(message, process, closed.promise, run, requestIDs).catch((error) => errors.push(String(error)))
    })
    // The SDK closes stdin to stop `claude`
    process.stdin.on("end", () => process.exit(0, null))
    return process
  }

  async function answer(
    message: any,
    process: FakeProcess,
    closed: Promise<void>,
    run: Run,
    requestIDs: Map<string, string>,
  ) {
    const type =
      message.type === "user"
        ? "user"
        : message.request?.subtype === "initialize"
          ? "startup"
          : message.request?.subtype
    // Embedded Romacode loads plugins for several locations. Its login probes are independent of chat ordering.
    if (probeReply && isProbe(run.args) && type === "startup") {
      process.stdout.write(JSON.stringify(startupResponse(message.request_id, probeReply)) + "\n")
      return
    }
    const step = script[next]
    const matche"#;
