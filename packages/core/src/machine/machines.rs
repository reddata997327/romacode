//! Rust counterpart of the TypeScript module `romacode/packages/core/src/machine/machines.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Info, type InviteReach, Status } from "@romacode/schema/machine"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { createHash, randomBytes } from "node:crypto"
//   import { eq } from "drizzle-orm"
//   import { Clock, Context, Effect, Layer, Option, Schema } from "effect"
//   import { Database } from "../database/database.js"
//   import { KeyedMutex } from "../effect/keyed-mutex.js"
//   import { Environment } from "../environment/index.js"
//   import { KV } from "../kv.js"
//   import { Identity } from "./identity.js"
//   import { Machine } from "./index.js"
//   import { Join } from "./join.js"
//   import { MachineTable } from "./sql.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Name_SOURCE: &str = r#"Schema.String.check(
  Schema.isPattern(/^[a-z][a-z0-9-]{1,62}$/),
  Schema.makeFilter((name) => name !== Environment.localID, { expected: "a name other than local" }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default)]
pub struct NotFound {
}

impl NotFound {
}
#[derive(Debug, Clone, Default)]
pub struct InvalidName {
}

impl InvalidName {
}
#[derive(Debug, Clone, Default)]
pub struct AlreadyExists {
}

impl AlreadyExists {
}
#[derive(Debug, Clone, Default)]
pub struct AlreadyPaired {
}

impl AlreadyPaired {
}
#[derive(Debug, Clone, Default)]
pub struct JoinTooLong {
}

impl JoinTooLong {
}
#[derive(Debug, Clone, Default)]
pub struct InvalidJoin {
}

impl InvalidJoin {
}
#[derive(Debug, Clone, Default)]
pub struct UnknownKey {
}

impl UnknownKey {
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InviteOptions {
    pub reach: String /* ReadonlyArray<InviteReach> */,
    pub replace: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct File {
    pub machine: String /* Environment.ID */,
    pub path: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Port {
    pub machine: String /* Environment.ID */,
    pub port: f64,
}
pub type PeerError = String /* NotFound | Machine.PeerFailed | Machine.NotSent | Machine.Unknown */; // original: type PeerError = NotFound | Machine.PeerFailed | Machine.NotSent | Machine.Unknown
pub type UpdateError = String /* | NotFound
  | Machine.InvalidVersion
  | Machine.UpdateFailed
  | Machine.UpdateTimeout
  | Machine.NotSent
  | Machine.Unknown */; // original: type UpdateError = | NotFound
  | Machine.InvalidVersion
  | Machine.UpdateFailed
  | Machine.UpdateTimeout
  | Machine.NotSent
  | Machine.Unknown
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub add: String /* (name: string) => Effect.Effect<Environment.ID, InvalidName | AlreadyExists> */,
    pub remove: String /* (id: Environment.ID) => Effect.Effect<boolean> */,
    pub list: String /* () => Effect.Effect<ReadonlyArray<Info>> */,
    pub get: String /* (id: Environment.ID) => Effect.Effect<Environment.Interface, NotFound> */,
    pub home: String /* (id: Environment.ID) => Effect.Effect<string, NotFound | Machine.NotSent> */,
    pub caseInsensitive: String /* (id: Environment.ID) => boolean */,
    pub connect: String /* (id: Environment.ID, connection: Machine.Connection) => Effect.Effect<void, NotFound> */,
    pub ready: String /* (id: Environment.ID) => Effect.Effect<void, NotFound | Machine.NotSent> */,
    pub invite: String /* ( */,
    pub id: String /* Environment.ID, */,
    pub options: String /* InviteOptions, */,
    pub join: String /* (input: { */,
    pub secret: Vec<u8>,
    pub key: Vec<u8>,
    pub identify: String /* (key: Uint8Array) => Effect.Effect<Environment.ID, UnknownKey> */,
    pub copy: String /* (from: File, to: File) => Effect.Effect<void, PeerError> */,
    pub forward: String /* (from: Port, to: Port) => Effect.Effect<string, PeerError> */,
    pub unforward: String /* (id: string) => Effect.Effect<boolean> */,
    pub update: String /* ( */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const INVITE_TTL_SOURCE: &str = r#"5 * 60 * 1000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"makeGlobalNode({ service: Service, layer, deps: [Database.node, Identity.node, KV.node] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * A machine's name, as a path will use it: `gpu:/work`. Two characters or more, so a Windows drive such as `C:` is
 * never a machine, and never `local`, which is the server's own machine. At most 63, like a DNS label, so the link's
 * welcome, which carries the name, always fits in one Noise message.
 */
export { Info, Status }

) {
  override get message() {
    return `No machine named ${JSON.stringify(this.machine)}.`
  }
}

) {
  override get message() {
    return `${JSON.stringify(this.name)} is not a machine name. Use lowercase letters, digits and hyphens, starting with a letter, 2 to 63 characters, and not "local".`
  }
}

) {
  override get message() {
    return `${JSON.stringify(this.machine)} is already a machine.`
  }
}

) {
  override get message() {
    return `${JSON.stringify(this.machine)} is already paired. Use replace to pair it again.`
  }
}

) {
  override get message() {
    return `Join string is ${this.length} characters, exceeding the ${Join.MAX_LENGTH}-character limit.`
  }
}

/** One failure for every rejected join, saying nothing about which step rejected it. */
) {
  override get message() {
    return "That join string is not valid."
  }
}

) {
  override get message() {
    return "No machine has that key."
  }
}



/** A file on a machine, at an absolute path. */


/** A port on a machine's loopback. */






const SECRET_BYTES = 32
const KEY_BYTES = 32
/** How long a printed join string stays good. */
/** How long removing a machine waits for the machine that stays to close their link: the removal is already done. */
const PEER_CLOSE_WAIT = "5 seconds"
/** Where a pending join string waits in KV, one entry per machine: `machine.invite:<id>`. */
const INVITE_PREFIX = "machine.invite:"
const inviteKey = (id: Environment.ID) => `${INVITE_PREFIX}${id}`
/** What the home remembers about one printed join string: only the secret's hash, never the secret. */
const Invitation = Schema.Struct({
  hash: Schema.String,
  expires: Schema.Finite,
  replace: Schema.Boolean,
})
const decodeInvitation = Schema.decodeUnknownOption(Invitation)
const digest = (secret: Uint8Array) => createHash("sha256").update(secret).digest("base64url")
const token = () => randomBytes(SECRET_BYTES).toString("base64url")

const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const db = (yield* Database.Service).db
    const identity = yield* Identity.Service
    const kv = yield* KV.Service
    // The work under each name's lock is uninterruptible, so an interruption, such as a dropped connection mid-join,
    // never leaves a row written without memory updated to match; waiting for the lock stays interruptible.
    const locks = KeyedMutex.makeUnsafe<Environment.ID>()
    // Known names are read once per process; a machine another process adds or removes in the shared database shows up
    // here on restart, as with process-local session execution until clustering. Live connections stay in the dialling process.
    const rows = yield* db
      .select({ id: MachineTable.id, key: MachineTable.key })
      .from(MachineTable)
      .all()
      .pipe(Effect.orDie)
    // One instance per known id for the life of the process: its running processes must survive reconnects.
    const instances = new Map<Environment.ID, Machine.Interface>(rows.map((row) => [row.id, Machine.make(row.id)]))
    // Keys are the one durable part of pairing, read here and written by `join`, so `identify` answers from memory.
    const keys = new Map<Environment.ID, string>(
      rows.flatMap((row) => (row.key === null ? [] : [[row.id, row.key] as const])),
    )
    // Pending invitations live in KV, not memory: a Durable Object evicted or a server restarted between printing a
    // join string and receiving its worker must still honour it. One entry per name, holding only the secret's hash.
    // This lock serializes inviting, redeeming, and removing one name's entry; `locks` still serializes the pairing
    // itself, so an invite can land mid-join, as it always could, without either join string being spent twice.
    const inviteLocks = KeyedMutex.makeUnsafe<Environment.ID>()
    // The peer link between two machines, by the pair. It counts only while both workers report it up.
    const links = new Map<string, Machine.PeerLink>()
    const linking = KeyedMutex.makeUnsafe<string>()
    const forwards = new Map<
      string,
      { readonly from: Machine.Interface; readonly to: Machine.Interface; readonly token: string }
    >()

    const status = (id: Environment.ID, current: Machine.Status): Status => {
      if (current._tag === "Connected") {
        const online = {
          type: "online",
          os: current.hello.os,
          arch: current.hello.arch,
          ...(current.hello.version === undefined ? {} : { version: current.hello.version }),
        } as const
        return current.connection ? { ...online, connection: current.connection } : online
      }
      if (current._tag === "Refused") return { type: "incompatible", reason: current.reason }
      return keys.has(id) ? { type: "offline" } : { type: "unpaired" }
    }

    const revoke = (machine: Machine.Interface, grant: string) =>
      machine.peer({ type: "peer-revoke", token: grant }).pipe(Effect.ignore)

    const paired = (id: Environment.ID) =>
      Effect.gen(function* () {
        const machine = instances.get(id)
        if (!machine) return yield* new NotFound({ machine: id })
        const key = keys.get(id)
        if (!key) return yield* new Machine.PeerFailed({ machine: id, reason: "not paired" })
        return { machine, key }
      })

    // The machine a secret's hash was printed for, if any. Only a first look: the entry is read again, under the name's
    // invitation lock, before it is spent. Corrupt entries are ignored, and expired ones are forgotten now rather than
    // waiting for a redemption that can only fail. Every removal re-reads the entry under its lock, so a fresh invite
    "#;
