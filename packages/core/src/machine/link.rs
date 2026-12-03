//! Rust counterpart of the TypeScript module `romacode/packages/core/src/machine/link.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Cause, Effect, Option, Result, Schema } from "effect"
//   import { Environment } from "../environment/index.js"
//   import { Frames } from "./frames.js"
//   import { Identity } from "./identity.js"
//   import { Machine } from "./index.js"
//   import { Machines } from "./machines.js"
//   import { Noise } from "./noise.js"
//   import { FromWorker, Hello, ToWorker, WORKER_VERSION } from "./wire.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Resumable_SOURCE: &str = r#"Schema.Struct({
  machine: Environment.ID,
  hello: Hello,
  transport: Schema.Struct({ send: CipherStateSnapshot, receive: CipherStateSnapshot }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Resumable = String /* typeof Resumable.Type */; // original: type Resumable = typeof Resumable.Type
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ServeOptions {
    pub persist: Option<String /* (state: Resumable | undefined) => void */>,
}
#[derive(Debug, Clone, Default)]
pub struct Closed {
}

impl Closed {
}
#[derive(Debug, Clone, Default)]
pub struct Refused {
}

impl Refused {
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Carrier {
    pub describe: Option<String /* Machine.Connection["describe"] */>,
    pub send: String /* (message: Uint8Array) => Effect.Effect<void> */,
    pub receive: String /* Effect.Effect<Uint8Array, Closed> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Fixed {
    pub static: Option<String /* Noise.KeyPair */>,
    pub ephemeral: Option<String /* Noise.KeyPair */>,
    pub rekeyInterval: Option<f64>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DialOptions {
    pub home: Vec<u8>,
    pub identity: String /* Identity.Key */,
    pub secret: Option<Vec<u8>>,
}
pub const accept_SOURCE: &str = r#"Effect.fn("Link.accept")(
  function* (carrier: Carrier, fixed: Fixed = {}) {
    const machines = yield* Machines.Service
    const accepted = yield* handshake(carrier, authenticateMachine(machines), fixed)
    return { machine: accepted.machine, send: accepted.ciphers.send, receive: accepted.ciphers.receive }
  },
  Effect.timeout(DEADLINE),
  Effect.catchCause(refuse("Link.accept")),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ParsedHello = String /* | { readonly _tag: "Accepted" */; // original: type ParsedHello = | { readonly _tag: "Accepted"
pub const parseHello_SOURCE: &str = r#"(bytes: Uint8Array): ParsedHello => {
  const unreadable: ParsedHello = { _tag: "Rejected", reason: { type: "protocol-error" } }
  const message = Option.flatMap(decodeUtf8(bytes), decodeJson)
  const version = Option.flatMap(message, decodeHelloProtocol)
  if (Option.isNone(message) || Option.isNone(version)) return unreadable
  if (version.value.protocol !== PROTOCOL)
    return { _tag: "Rejected", reason: { type: "protocol-mismatch", worker: version.value.protocol, server: PROTOCOL } }
  const hello = decodeHello(message.value)
  if (Option.isNone(hello)) return unreadable
  return { _tag: "Accepted", hello: hello.value }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const logRefusal_SOURCE: &str = r#"(machine: Environment.ID, reason: Machine.Refusal) =>
  Effect.logWarning(`Refused machine ${machine}: ${Machine.describeRefusal(reason)}`)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const serve_SOURCE: &str = r#"Effect.fn("Link.serve")(function* (
  carrier: Carrier,
  fixed: Fixed = {},
  options: ServeOptions = {},
) {
  const machines = yield* Machines.Service
  return yield* serveWith(carrier, authenticateMachine(machines), machines.refuse, fixed, options)
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const resume_SOURCE: &str = r#"Effect.fn("Link.resume")(function* (
  carrier: Carrier,
  state: Resumable,
  fixed: Fixed = {},
  options: ServeOptions = {},
) {
  const transport = yield* Effect.fromResult(Noise.restoreTransport(state.transport)).pipe(
    Effect.mapError(() => new Refused()),
  )
  const interval = fixed.rekeyInterval ?? REKEY_INTERVAL
  // Only the count since the last rekey matters, and it stays exact however large the nonce.
  const ciphers = Frames.rekeying(transport, interval, {
    sent: Number(state.transport.send.nonce % BigInt(interval)),
    received: Number(state.transport.receive.nonce % BigInt(interval)),
  })
  return yield* open(carrier, { machine: state.machine, hello: state.hello, transport, ciphers }, options)
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const serveDirect_SOURCE: &str = r#"Effect.fn("Link.serveDirect")(function* (
  carrier: Carrier,
  options: { readonly machine: Environment.ID"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const dial_SOURCE: &str = r#"Effect.fn("Link.dial")(
  function* (carrier: Carrier, options: DialOptions) {
    const home = new Uint8Array(options.home)
    const secret = options.secret === undefined ? NO_SECRET : new Uint8Array(options.secret)
    if (secret.length !== KEY) return yield* new Refused()
    const local = options.static ?? Noise.generateKeyPair()
    const noise = yield* Effect.fromResult(
      Noise.handshake({ initiator: true, prologue: PROLOGUE, static: local, ephemeral: options.ephemeral }),
    )
    yield* carrier.send(yield* Effect.fromResult(noise.write(new Uint8Array(0))))
    const h1 = yield* Effect.fromNullishOr(noise.hash)
    const payload = yield* Effect.fromResult(noise.read(yield* receive(carrier, SECOND)))
    const signed = concat(HOME, yield* Effect.fromNullishOr(noise.remoteStatic), h1)
    if (!same(payload.subarray(0, KEY), home) || !Identity.verify(home, signed, payload.subarray(KEY)))
      return yield* new Refused()
    const signature = options.identity.sign(concat(MACHINE, local.publicKey, yield* Effect.fromNullishOr(noise.hash)))
    const flag = Uint8Array.of(options.secret === undefined ? 0 : 1)
    yield* carrier.send(
      yield* Effect.fromResult(noise.write(concat(options.identity.publicKey, signature, flag, secret))),
    )
    const ciphers = Frames.rekeying(yield* Effect.fromResult(noise.split()), options.rekeyInterval ?? REKEY_INTERVAL)
    const welcome = utf8.decode(yield* Effect.fromResult(ciphers.receive.decrypt(yield* carrier.receive)))
     ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const connect_SOURCE: &str = r#"Effect.fn("Link.connect")(function* (carrier: Carrier, options: DialOptions) {
  const dialed = yield* dial(carrier, options)
  const frames = yield* Frames.open(carrier, dialed, { decode: toWorker.decode, encode: fromWorker.encode })
  return { machine: dialed.machine, send: frames.send, messages: frames.messages }
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const workerCodec_SOURCE: &str = r#"{
  // A second hello is as bad as any other message that is not valid here.
  decode: (bytes) =>
    Effect.flatMap(fromWorker.decode(bytes), (message) =>
      message.type === "hello" ? Effect.fail(new Refused()) : Effect.succeed(message),
    ),
  encode: toWorker.encode,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The handshake that opens a link between the home (the Romacode server) and a machine that connects to it: a worker
// today, any client later. The side that opens the connection calls `dial`; the home calls `accept`. Both end holding
// the peer's proven identity and two ciphers for everything that follows, over a carrier that may pass through relays
// neither side trusts.
//
// It is Noise XX with the dialling side as initiator. Each side proves its long-term Ed25519 identity by signing a
// Noise static key made for this one connection together with the handshake hash so far. The home proves itself
// first, in message 2; the dialling side checks it against the home key it was given before it writes message 3, the
// one that carries its own identity and, on first contact, its join secret. Every field is fixed-size raw bytes, so the
// Rust worker reads and writes these without lengths or JSON:
//
//   1  worker -> home   e                                                                        32 bytes
//   2  home -> worker   e, s, { home key || sign(home key, HOME || home static || h1) }         192 bytes
//   3  worker -> home   s, { worker key || sign(worker key, MACHINE || worker static || h2)
//                              || has secret || secret }                                         193 bytes
//   then the home's first transport message, the machine's name in UTF-8, and frames.ts from there on
//
// h1 is the hash once message 1 is read and h2 once message 2 is read; both sides hold the same h at each step.
//
// Bytes are copied on the way in and on the way out, as in noise.ts.

const text = (value: string) => new TextEncoder().encode(value)
const PROTOCOL = Hello.fields.protocol.literal
// Matches Rust romacode-worker's `is_valid_machine_name`: `Machines.Name` (^[a-z][a-z0-9-]{1,62}$ and != "local").
const isWelcomeName = Schema.is(Machines.Name)
const isValidWelcomeName = (name: string): boolean => isWelcomeName(name)
const toWelcomeName = (machine: string) => {
  if (isValidWelcomeName(machine)) return machine
  const slug = machine.toLowerCase().replace(/[^a-z0-9-]/g, "-")
  const candidate = (/^[a-z]/.test(slug) ? slug : `w-${slug}`).slice(0, 63)
  return isValidWelcomeName(candidate) ? candidate : "workspace"
}
const PROLOGUE = text("romacode-link-v1")
const HOME = text("romacode-link-v1/home:")
const MACHINE = text("romacode-link-v1/machine:")
const KEY = 32
const SIGNATURE = 64
const TAG = 16
// A reconnect sends zeros where an enrolment sends its secret, so a relay cannot tell the two apart by length.
const NO_SECRET = new Uint8Array(KEY)
const FIRST = KEY
const SECOND = KEY + KEY + TAG + (KEY + SIGNATURE) + TAG
const THIRD = KEY + TAG + (KEY + SIGNATURE + 1 + KEY) + TAG
const DEADLINE = "10 seconds"
/** Each direction rekeys after this many transport messages: 2^20 frames of at most 64 KiB is 64 GiB per AES-GCM key. */
const REKEY_INTERVAL = 2 ** 20

/** A CipherState as JSON: its key in base64url and its nonce in decimal, so a nonce past 2^53 keeps every digit. */
const CipherStateSnapshot = Schema.Struct({ key: Schema.Uint8ArrayFromBase64Url, nonce: Schema.BigIntFromString })

/**
 * What `resume` needs to carry on a link `serve` was serving, with no handshake and no hello: the machine the handshake
 * proved, the hello the driver is given, and both ciphers as they stand. Its JSON form fits a Durable Object WebSocket
 * attachment. The transport inside is a live key and nonce: whoever holds it must keep a single copy in use, see
 * `Noise.Transport.snapshot`.
 */


/** The carrier ended: the connection under it closed. */
) {}

/**
 * One failure for every refused handshake, on either side, saying nothing about which step refused it. The caller
 * closes the carrier; nothing more is sent on it.
 */
) {
  override get message() {
    return "The link was refused."
  }
}

/**
 * Carries one binary message at a time, in order: a WebSocket, through whatever relays it. Both `send` and `receive`
 * must be interruptible, or `accept`'s deadline cannot cut short a peer that stops reading or writing.
 */


/**
 * Only for tests: the pinned transcript fixes the key pairs, and the rekey tests shorten the interval. Production
 * callers never set these and get fresh key pairs for every connection and a rekey every 2^20 messages.
 */




type Authenticate = (peer: {
  readonly key: Uint8Array
  readonly hasSecret: boolean
  readonly secret: Uint8Array
}) => Effect.Effect<Environment.ID, Refused>

// A key the home already knows is a reconnect whatever else the message carries; an unknown key needs a valid secret.
const authenticateMachine =
  (machines: Machines.Interface): Authenticate =>
  (peer) =>
    machines.identify(peer.key).pipe(
      Effect.catch(() => {
        if (peer.hasSecret)
          return machines.join({ secret: peer.secret, key: peer.key }).pipe(Effect.mapError(() => new Refused()))
        return Effect.fail(new Refused())
      }),
    )

/**
 * Logs why this side refused a handshake, then fails with the bare `Refused`: the peer still learns nothing. Defects
 * (such as an unexpected crypto crash) warn; ordinary refusals (bad key, timeout, closed peer) stay at debug so an
 * unauthenticated peer cannot spam warnings.
 */
const refuse = (step: string) => (cause: Cause.Cause<unknown>) =>
  (Cause.hasInterruptsOnly(cause)
    ? Effect.void
    : Cause.hasDies(cause)
      ? Effect.logWarning(`${step} refused the link`, cause)
      : Effect.logDebug(`${step} refused the link`, cause)
  ).pipe(Effect.andThen(Effect.fail(new Refused())))

/**
 * The home's side, called with the carrier of a connection it received.
 *
 * Proves the home's key to the peer, then requires the peer's proof of its own key. A key the home has paired is a
 * reconnect; a key it has not is paired only with a valid join secret for one of its machines. On success the home
 * has already sent the welcome, the machine's name, and returns that machine's id with `send` and `receive`"#;
