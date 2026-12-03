//! Rust counterpart of the TypeScript module `romacode/packages/core/src/machine/noise.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createCipheriv, createDecipheriv, createHash, createHmac, randomBytes } from "node:crypto"
//   import { Result } from "effect"
//   import { derivePublicKey, sharedSecret } from "#x25519"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum Failure {
    Wrongstep,
    Badmessage,
    Toolong,
    Badkey,
    Badnonce,
}
impl Failure {
    pub fn as_str(&self) -> &'static str {
        match self {
            Failure::Wrongstep => "WrongStep",
            Failure::Badmessage => "BadMessage",
            Failure::Toolong => "TooLong",
            Failure::Badkey => "BadKey",
            Failure::Badnonce => "BadNonce",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Transport {
    pub send: String /* { */,
    pub encrypt: String /* (plaintext: Uint8Array) => Result.Result<Uint8Array, Failure> */,
    pub rekey: String /* () => void */,
    pub receive: String /* { */,
    pub decrypt: String /* (ciphertext: Uint8Array) => Result.Result<Uint8Array, Failure> */,
    pub snapshot: String /* () => Result.Result<TransportSnapshot, Failure> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CipherStateSnapshot {
    pub key: Vec<u8>,
    pub nonce: i128,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TransportSnapshot {
    pub send: CipherStateSnapshot,
    pub receive: CipherStateSnapshot,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeyPair {
    pub publicKey: Vec<u8>,
    pub privateKey: Vec<u8>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Options {
    pub initiator: bool,
    pub prologue: Vec<u8>,
    pub static: KeyPair,
    pub ephemeral: Option<KeyPair>,
}
pub const generateKeyPair_SOURCE: &str = r#"() => derive(new Uint8Array(randomBytes(DHLEN)))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const keyPair_SOURCE: &str = r#"(privateKey: Uint8Array) =>
  privateKey.length === DHLEN ? Result.succeed(derive(new Uint8Array(privateKey))) : badKey"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const handshake_SOURCE: &str = r#"(options: Options) => {
  const keys = options.ephemeral ? [options.static, options.ephemeral] : [options.static]
  if (!keys.every((pair) => pair.publicKey.length === DHLEN && pair.privateKey.length === DHLEN)) return badKey
  // Read once: a role or key changed on `options` later must not reach this handshake.
  const initiator = options.initiator
  const s = copyKeyPair(options.static)
  const e = options.ephemeral ? copyKeyPair(options.ephemeral) : generateKeyPair()
  // Section 5.2 InitializeSymmetric: the name fits in HASHLEN, so h is the name padded with zeros, not its hash.
  let h = new Uint8Array(HASHLEN)
  h.set(Buffer.from(PROTOCOL_NAME))
  let ck = h
  let cipher = cipherState(undefined)
  let re: Uint8Array | undefined
  let rs: Uint8Array | undefined
  let step = 0
  let taken = false
  let failed = false

  const mixHash = (data: Uint8Array) => {
    h = new Uint8Array(createHash("sha256").update(h).update(data).digest())
  }
  const mixKey = (inputKeyMaterial: Uint8Array) => {
    const [chainingKey, tempK] = hkdf(ck, inputKeyMaterial)
    ck = chainingKey
    cipher = cipherState(tempK)
  }
  const encryptAndHash = (plaintext: Uint8Array) =>
    Result.map(cipher.encryptWithAd(h, plaintext), (ciphertext) => {
      mixHash(ciphertext)
      return ciphertext
    })
  const decryptAndHash = (ciphertext: Uint8Array) =>
    Result.map(cipher.decryptWithAd(h, ciphertext), (plaintext) => {
      mixHash(ciphertext)
      return plaintext
    })
  // Section 7: in ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const restoreTransport_SOURCE: &str = r#"(snapshot: TransportSnapshot) => {
  const states = [snapshot.send, snapshot.receive]
  if (!states.every((state) => state.key.length === DHLEN)) return badKey
  if (!states.every((state) => state.nonce >= 0n && state.nonce < MAX_NONCE)) return badNonce
  return Result.succeed(
    transport(
      cipherState(new Uint8Array(snapshot.send.key), snapshot.send.nonce),
      cipherState(new Uint8Array(snapshot.receive.key), snapshot.receive.nonce),
    ),
  )
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Noise_XX_25519_AESGCM_SHA256 as the Noise Protocol Framework, revision 34, defines it:
// https://noiseprotocol.org/noise.html. Section numbers below refer to that text.
//
// Bytes are copied on the way in and on the way out: this module never keeps an array its caller holds and never hands
// out one it keeps, so a caller reusing a socket buffer or filling a returned key cannot change a handshake.

const PROTOCOL_NAME = "Noise_XX_25519_AESGCM_SHA256"
const DHLEN = 32
const HASHLEN = 32
const TAGLEN = 16
const MAX_MESSAGE = 65_535
const MAX_NONCE = 2n ** 64n - 1n
const EMPTY = new Uint8Array(0)
// Section 7.5. XX has no pre-messages; the initiator writes messages 1 and 3, the responder message 2.
const PATTERN = [["e"], ["e", "ee", "s", "es"], ["s", "se"]] as const

/**
 * Every failure ends the handshake or cipher it came from: later calls fail with `WrongStep`. `BadKey` is a key that
 * is not 32 bytes, refused before a key pair, handshake or restored transport exists; `BadNonce` a restored nonce
 * that is negative or spent.
 */
const wrongStep = Result.fail<Failure>("WrongStep")
const badMessage = Result.fail<Failure>("BadMessage")
const tooLong = Result.fail<Failure>("TooLong")
const badKey = Result.fail<Failure>("BadKey")
const badNonce = Result.fail<Failure>("BadNonce")

/** The two CipherStates of section 5.2's Split: one for the messages this side sends, one for those it receives. */


/** One CipherState of section 5.1: its key k, and n, the nonce of the next message it encrypts or decrypts. */




/**
 * Raw 32-byte X25519 keys. Nothing here zeroes a private key after use: the runtime keeps copies this module cannot
 * reach, so it would be theatre. Dropping the handshake when it is done is the real lifetime control.
 */




/** Section 12.1 GENERATE_KEYPAIR: any 32 random bytes are an X25519 private key. */
/** The key pair of a raw 32-byte X25519 private key. */
/** Section 5.3: an XX HandshakeState for one side, or `BadKey` when a key in `options` is not 32 bytes. */
 each side uses the
  // private key it holds and the public key it received.
  const mixDh = (token: "ee" | "es" | "se") => {
    const local = initiator ? token[0] : token[1]
    const remote = initiator ? token[1] : token[0]
    const remoteKey = remote === "e" ? re : rs
    if (remoteKey === undefined) return badMessage
    return Result.map(dh(local === "e" ? e : s, remoteKey), mixKey)
  }
  const turn = (writing: boolean) => !failed && step < PATTERN.length && (step % 2 === 0) === (initiator === writing)
  const guard = <A>(result: Result.Result<A, Failure>) => {
    if (Result.isFailure(result)) failed = true
    return result
  }

  mixHash(options.prologue)

  return Result.succeed({
    /** Section 5.3 WriteMessage: the next handshake message, carrying `payload`. */
    write: (payload: Uint8Array) =>
      guard(
        Result.gen(function* () {
          if (!turn(true)) return yield* wrongStep
          const parts: Uint8Array[] = []
          for (const token of PATTERN[step]) {
            if (token === "e") {
              parts.push(e.publicKey)
              mixHash(e.publicKey)
              continue
            }
            if (token === "s") {
              parts.push(yield* encryptAndHash(s.publicKey))
              continue
            }
            yield* mixDh(token)
          }
          parts.push(yield* encryptAndHash(payload))
          const message = new Uint8Array(Buffer.concat(parts))
          if (message.length > MAX_MESSAGE) return yield* tooLong
          step++
          return message
        }),
      ),
    /** Section 5.3 ReadMessage: the payload inside the peer's next handshake message. */
    read: (message: Uint8Array) =>
      guard(
        Result.gen(function* () {
          if (!turn(false)) return yield* wrongStep
          if (message.length > MAX_MESSAGE) return yield* tooLong
          let offset = 0
          for (const token of PATTERN[step]) {
            if (token === "e") {
              if (message.length - offset < DHLEN) return yield* badMessage
              re = new Uint8Array(message.subarray(offset, offset + DHLEN))
              offset += DHLEN
              mixHash(re)
              continue
            }
            if (token === "s") {
              const length = DHLEN + (cipher.hasKey() ? TAGLEN : 0)
              if (message.length - offset < length) return yield* badMessage
              rs = yield* decryptAndHash(message.subarray(offset, offset + length))
              offset += length
              continue
            }
            yield* mixDh(token)
          }
          const payload = yield* decryptAndHash(message.subarray(offset))
          step++
          return payload
        }),
      ),
    /** The peer's static public key, once the message carrying it has been read and authenticated. */
    get remoteStatic() {
      return failed || rs === undefined ? undefined : new Uint8Array(rs)
    },
    /**
     * The handshake hash h so far: before message 1 it covers the protocol name and prologue, after each message every
     * message up to it. Once the handshake is complete it is the channel binding of section 11.2.
     */
    get hash() {
      return failed ? undefined : new Uint8Array(h)
    },
    /** Section 5.2 Split, once: a second pair of CipherStates with the same keys would reuse nonces. */
    split: () => {
      if (failed || taken || step < PATTERN.length) return guard(wrongStep)
      taken = true
      const [initiatorToResponder, responderToInitiator] = hkdf(ck, EMPTY)
      return Result.succeed(
        transport(
          cipherState(initiator ? initiatorToResponder : responderToInitiator),
          cipherState(initiator ? responderToInitiator : initiatorToResponder),
        ),
      )
    },
  })
}

/**
 * The transport a `snapshot` was taken of, carrying on from its nonces: what it encrypts, decrypts and rekeys is
 * byte for byte what the original would have. `BadKey` when a key is not 32 bytes, "#;
