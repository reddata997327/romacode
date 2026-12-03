//! Rust counterpart of the TypeScript module `romacode/packages/core/src/machine/driver.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Refusal, type Transport } from "@romacode/schema/machine"
//   import { CrossSpawnSpawner } from "@romacode/util/cross-spawn-spawner"
//   import { posix, win32 } from "node:path"
//   import { Cause, Deferred, Duration, Effect, PlatformError, Queue, Redacted, Schema, Sink, Stream } from "effect"
//   import { ChildProcess, ChildProcessSpawner } from "effect/process"
//   import { Environment } from "../environment/index.js"
//   import { Failed, NotFound, WrongKind, type DirEntry, type FileInfo } from "../environment/files.js"
//   import { Frames } from "./frames.js"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const describeRefusal_SOURCE: &str = r#"(refusal: Refusal) => {
  switch (refusal.type) {
    case "protocol-mismatch":
      return `worker speaks protocol ${refusal.worker}, this server needs ${refusal.server}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Offline_SOURCE: &str = r#"Schema.Union([
  Schema.TaggedStruct("Disconnected", {}),
  /** The worker's last connection was refused, and it has not connected since. */
  Schema.TaggedStruct("Refused", { reason: Refusal }),
])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Offline = String /* typeof Offline.Type */; // original: type Offline = typeof Offline.Type
#[derive(Debug, Clone, Default)]
pub struct NotSent {
}

impl NotSent {
}
#[derive(Debug, Clone, Default)]
pub struct Unknown {
}

impl Unknown {
}
pub const LostReason_SOURCE: &str = r#"Schema.Union([
  /** A new worker instance answered: every process the old one held is gone. */
  Schema.TaggedStruct("Restarted", {}),
  /** The same worker reconnected without listing the process. */
  Schema.TaggedStruct("Missing", {}),
  /** The worker refused to resume the process's output, for the reason it gave. */
  Schema.TaggedStruct("Refused", { detail: Schema.String }),
])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type LostReason = String /* typeof LostReason.Type */; // original: type LostReason = typeof LostReason.Type
#[derive(Debug, Clone, Default)]
pub struct ProcessLost {
}

impl ProcessLost {
}
#[derive(Debug, Clone, Default)]
pub struct PeerFailed {
}

impl PeerFailed {
}
#[derive(Debug, Clone, Default)]
pub struct InvalidVersion {
}

impl InvalidVersion {
}
#[derive(Debug, Clone, Default)]
pub struct UpdateFailed {
}

impl UpdateFailed {
}
#[derive(Debug, Clone, Default)]
pub struct UpdateTimeout {
}

impl UpdateTimeout {
}
pub const UpdateResult_SOURCE: &str = r#"Schema.Struct({
  version: Version,
  state: UpdateState,
  runningProcesses: Schema.optionalKey(Schema.Int),
  activeForwards: Schema.optionalKey(Schema.Int),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type UpdateResult = String /* typeof UpdateResult.Type */; // original: type UpdateResult = typeof UpdateResult.Type
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UpdateOptions {
    pub version: Option<String>,
    pub mode: Option<UpdateMode>,
}
pub const rules_SOURCE: &str = r#"(hello: Partial<Pick<Hello, "os" | "shell">>) => ({
  path: hello.os === "win32" ? win32 : posix,
  shell: hello.shell ?? "sh",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type PeerRequest = String /* PeerCall> = M extends unknown ? Omit<M, "req"> : never */; // original: type PeerRequest = PeerCall> = M extends unknown ? Omit<M, "req"> : never
pub type Status = String /* Offline | { readonly _tag: "Connected" */; // original: type Status = Offline | { readonly _tag: "Connected"
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Connection {
    pub describe: Option<String /* () => Transport */>,
    pub hello: Hello,
    pub send: String /* (message: ToWorker) => void */,
    pub messages: String /* Stream.Stream<Exclude<FromWorker, Hello>> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub environment: String /* Environment.Interface */,
    pub connect: String /* (connection: Connection) => Effect.Effect<void> */,
    pub close: String /* (error: Error) => void */,
    pub connected: String /* Effect.Effect<Hello, NotSent> */,
    pub hello: String /* () => Hello */,
    pub caseInsensitive: String /* () => boolean */,
    pub status: String /* () => Status */,
    pub peer: String /* (request: PeerRequest) => Effect.Effect<void, PeerFailed | NotSent | Unknown> */,
    pub links: String /* () => ReadonlySet<PeerLink> */,
    pub update: String /* ( */,
    pub options: Option<String /* UpdateOptions, */>,
}
pub const make_SOURCE: &str = r#"(id: Environment.ID): Interface => {
  // Each change to this state, with the messages it sends, is one synchronous step: nothing else runs and nothing is
  // interrupted half-way through one, so a command is never reported unsent after it was sent. Hence the plain
  // variables and the `Unsafe` calls.
  // Every collection `busy` counts reports its changes, so no change is missed wherever it is made.
  const processes = new Watched<ProcessID, Process>(() => report())
  let state: Offline | { readonly _tag: "Connected""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** How long a start whose connection was lost waits for the worker to come back before it is reported unknown. */
const START_GRACE = "15 seconds"
/** How long an update waits for the worker's first answer. */
const UPDATE_DEADLINE = "30 seconds"
/** The worker refuses a stdin write larger than 64 KiB. */
const MAX_STDIN_CHUNK_SIZE = 64 * 1024
const utf8 = new TextEncoder()

export { Refusal }

 ${
        refusal.worker < refusal.server ? "update romacode-worker on that machine" : "update Romacode on this server"
      }`
    case "protocol-error":
      return "worker sent a first message this server can't read; update romacode-worker on that machine"
  }
}

/** Why a machine has no connection to send on. */
const disconnected: Offline = { _tag: "Disconnected" }

) {
  override get message() {
    const message = `${this.machine} is offline, command not sent`
    return this.offline._tag === "Refused" ? `${message}: ${describeRefusal(this.offline.reason)}` : message
  }
}

) {
  override get message() {
    return `Lost connection to ${this.machine}. The command may or may not have started.`
  }
}

/** Why the worker can no longer give a process back. */
) {
  override get message() {
    switch (this.reason._tag) {
      case "Restarted":
        return `${this.machine}'s worker restarted, the process was lost`
      case "Missing":
        return `${this.machine}'s worker no longer has the process`
      case "Refused":
        return `${this.machine}'s worker refused to resume the process: ${this.reason.detail}`
    }
  }
}

/** A worker refused or could not finish a peer request. */
) {
  override get message() {
    return `${this.machine}: ${this.reason}`
  }
}

/** A worker version that is not `major.minor.patch`. */
) {
  override get message() {
    return `${JSON.stringify(this.version)} is not a worker version. Use major.minor.patch, such as ${WORKER_VERSION}.`
  }
}

/** A worker refused an update, for the `reason` it gave. */
) {
  override get message() {
    return `${this.machine}'s worker did not update: ${this.detail ?? this.reason}`
  }
}

/** A worker gave no answer to an update in time. */
) {
  override get message() {
    return `${this.machine}'s worker did not answer the update within ${UPDATE_DEADLINE}.`
  }
}

/** What a worker answered an update with: where the update is, and the work in progress it waits for. */


/** The path rules and shell of the machine that sent `hello`: Node names Windows `win32`. None is a POSIX `sh`. */
/** A peer request as the home asks for it, before it is given a `req`. */
/** A machine's connection now: connected with its hello, or offline and why. */
 readonly hello: Hello; readonly connection?: Transport }

/** One connection from the worker, as the endpoint that accepted it hands it over. */
n every change while it is current, whether the machine has work in
   * flight on it: a process, a file call, stdin write, peer request or update not yet answered, or a peer link up. Work in
   * flight lives in this home's memory alone, so an endpoint that can lose that memory with the connection still open
   * (a hibernating Durable Object) must not resume the connection without it.
   */
  readonly busy?: (busy: boolean) => void
}



type Reply = Extract<FromWorker, { type: "fs" }>
type PeerReply = Extract<FromWorker, { type: "peer" }>
type UpdateReply = Extract<FromWorker, { type: "update" }>

interface Link {
  readonly describe: Connection["describe"]
  readonly busy: Connection["busy"]
  readonly hello: Hello
  readonly send: Connection["send"]
  readonly lost: Deferred.Deferred<void>
  /** File calls sent on this connection and not yet answered. */
  readonly calls: Map<number, Deferred.Deferred<Reply, Unknown>>
  readonly inputs: Map<number, { id: ProcessID; reply: Deferred.Deferred<void, Error> }>
  /** Peer requests sent on this connection and not yet answered. */
  readonly peers: Map<number, Deferred.Deferred<PeerReply, Unknown>>
  /** Updates sent on this connection and not yet answered. */
  readonly updates: Map<number, Deferred.Deferred<UpdateReply, Unknown>>
  readonly links: Set<PeerLink>
  /** What `busy` was last told, so it hears only of changes. */
  told?: boolean
}

type OutputQueue = Queue.Queue<Uint8Array, PlatformError.PlatformError | Cause.Done>

interface ProcessQueues {
  readonly stdout: OutputQueue
  readonly stderr: OutputQueue
  readonly all: OutputQueue
}

interface Process {
  readonly started: Deferred.Deferred<number, Error>
  readonly output?: ProcessQueues
  readonly exited: Deferred.Deferred<Extract<FromWorker, { type: "exit" }>, Error>
  /** Bytes of output passed on so far, which is where an attach resumes. */
  delivered: number
  selectedView?: "merged" | "separate"
}

/** A file call as the files ask for it, before it is given a `req`. */
type Call<M = FileCall> = M extends unknown ? Omit<M, "type" | "req"> : never

/** A machine reached through a worker that dials in: its environment, and where the worker's connections arrive. */
 readonly link: Link } = disconnected
  const link = () => (state._tag === "Connected" ? state.link : undefined)
  const report = () => {
    const current = link()
    if (!current?.busy) return
    const busy =
      processes.size > 0 ||
      current.calls.size > 0 ||
      current.inputs.size > 0 ||
      current.peers.size > 0 ||
      current.updates.size > 0 ||
      current.links.size > 0
    if (current.told === busy) return
    current.told = busy
    current.busy(busy)
  }
  let next = Deferred.makeUnsafe<Link>()
  /** The worker behind the newest connection. Every process in `processes` was started on it. */
  let instance: Instance | undefined
  /** The newest hello, which says what kind of machine this is, kept while it is offline. */
  let reported: Hello | undefined
  let req = 0
  const notSent = () => new NotSent({ machine: id, offline: state._tag === "Connected" ? disconnected : state })
  const online = Effect.suspend(() => {
    const curre"#;
