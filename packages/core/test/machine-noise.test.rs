//! Rust counterpart of the TypeScript module `romacode/packages/core/test/machine-noise.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { createCipheriv, createHmac, createPrivateKey, createPublicKey, diffieHellman } from "node:crypto"
//   import { Noise } from "@romacode/core/machine/noise"
//   import { Result } from "effect"
//   import vectors from "./fixture/noise-xx-vectors.json"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Every Noise_XX_25519_AESGCM_SHA256 vector in tests/vectors/cacophony.txt and tests/vectors/snow.txt of
// https://github.com/mcginty/snow at commit 8ac60f51cfe3e010c84f0a454cc575ad9204fa12, copied unchanged.

const hex = (value: string) => new Uint8Array(Buffer.from(value, "hex"))
const text = (value: string) => new Uint8Array(Buffer.from(value))
const ok = <A>(result: Result.Result<A, Noise.Failure>) => Result.getOrThrow(result)
const flip = (message: Uint8Array, bit: number) => {
  const copy = message.slice()
  copy[bit >> 3] ^= 1 << (bit & 7)
  return copy
}

const pair = (prologue = text("romacode")) => {
  const initiatorStatic = Noise.generateKeyPair()
  const responderStatic = Noise.generateKeyPair()
  return {
    initiatorStatic,
    responderStatic,
    initiator: ok(Noise.handshake({ initiator: true, prologue, static: initiatorStatic })),
    responder: ok(Noise.handshake({ initiator: false, prologue, static: responderStatic })),
  }
}

/** Runs the whole handshake, from message 1 if the initiator has already written it, and returns its messages. */
const complete = (sides: ReturnType<typeof pair>, written?: Uint8Array) => {
  const first = written ?? ok(sides.initiator.write(text("one")))
  expect(ok(sides.responder.read(first))).toEqual(text("one"))
  const second = ok(sides.responder.write(text("two")))
  expect(ok(sides.initiator.read(second))).toEqual(text("two"))
  const third = ok(sides.initiator.write(text("three")))
  expect(ok(sides.responder.read(third))).toEqual(text("three"))
  return [first, second, third]
}

const transport = () => {
  const sides = pair()
  complete(sides)
  return { initiator: ok(sides.initiator.split()), responder: ok(sides.responder.split()) }
}

describe("Noise", () => {
  test("reproduces every published Noise_XX_25519_AESGCM_SHA256 vector", () => {
    const all = [...vectors["cacophony.txt"], ...vectors["snow.txt"]]
    expect(all).toHaveLength(2)
    for (const vector of all) {
      expect(vector.protocol_name).toBe("Noise_XX_25519_AESGCM_SHA256")
      const initiator = ok(
        Noise.handshake({
          initiator: true,
          prologue: hex(vector.init_prologue),
          static: ok(Noise.keyPair(hex(vector.init_static))),
          ephemeral: ok(Noise.keyPair(hex(vector.init_ephemeral))),
        }),
      )
      const responder = ok(
        Noise.handshake({
          initiator: false,
          prologue: hex(vector.resp_prologue),
          static: ok(Noise.keyPair(hex(vector.resp_static))),
          ephemeral: ok(Noise.keyPair(hex(vector.resp_ephemeral))),
        }),
      )
      // Messages alternate direction from the initiator's first, through the handshake and on into transport.
      const hashes = vector.messages.slice(0, 3).map((message, index) => {
        const sender = index % 2 === 0 ? initiator : responder
        const receiver = index % 2 === 0 ? responder : initiator
        expect(Buffer.from(ok(sender.write(hex(message.payload)))).toString("hex")).toBe(message.ciphertext)
        expect(ok(receiver.read(hex(message.ciphertext)))).toEqual(hex(message.payload))
        // The link signs h after messages 1 and 2, so both sides must agree on it at every step.
        expect(initiator.hash).toEqual(responder.hash)
        return Buffer.from(initiator.hash ?? []).toString("hex")
      })
      expect(new Set(hashes).size).toBe(3)
      if ("handshake_hash" in vector)
        expect(Buffer.from(initiator.hash ?? []).toString("hex")).toBe(vector.handshake_hash)
      expect(initiator.remoteStatic).toEqual(new Uint8Array(ok(Noise.keyPair(hex(vector.resp_static))).publicKey))
      expect(responder.remoteStatic).toEqual(new Uint8Array(ok(Noise.keyPair(hex(vector.init_static))).publicKey))
      const initiatorTransport = ok(initiator.split())
      const responderTransport = ok(responder.split())
      vector.messages.slice(3).forEach((message, index) => {
        // Transport message 0 is the fourth message overall, so the responder sends first.
        const sender = index % 2 === 0 ? responderTransport : initiatorTransport
        const receiver = index % 2 === 0 ? initiatorTransport : responderTransport
        expect(Buffer.from(ok(sender.send.encrypt(hex(message.payload)))).toString("hex")).toBe(message.ciphertext)
        expect(ok(receiver.receive.decrypt(hex(message.ciphertext)))).toEqual(hex(message.payload))
      })
    }
  })

  test("a handshake with fresh keys authenticates both sides and carries messages both ways", () => {
    const sides = pair()
    expect(sides.initiator.remoteStatic).toBeUndefined()
    expect(sides.initiator.hash).toEqual(sides.responder.hash)
    complete(sides)
    expect(sides.initiator.remoteStatic).toEqual(new Uint8Array(sides.responderStatic.publicKey))
    expect(sides.responder.remoteStatic).toEqual(new Uint8Array(sides.initiatorStatic.publicKey))
    expect(sides.initiator.hash).toHaveLength(32)
    expect(sides.initiator.hash).toEqual(sides.responder.hash)
    const initiator = ok(sides.initiator.split())
    const responder = ok(sides.responder.split())
    for (const round of [0, 1, 2]) {
      expect(ok(responder.receive.decrypt(ok(initiator.send.encrypt(text(`up ${round}`)))))).toEqual(
        text(`up ${round}`),
      )
      expect(ok(initiator.receive.decrypt(ok(responder.send.encrypt(text(`down ${round}`)))))).toEqual(
        text(`down ${round}`),
      )
    }
    expect(ok(responder.receive.decrypt(ok(initiator.send.encrypt(new Uint8Array(0)))))).toEqual(new Uint8Array(0))
  })

  test("a flipped bit in any handshake message fails the handshake", () => {
    // One bit per byte, a different bit each time, so the ignored top bit of an X25519 key is covered too.
    const cases = complete(pair()).flatMap((message, index) =>
      Array.from({ length: message.length }, (_, byte) => ({ index, bit: byte * 8 + (byte % 8) })),
    )
    for (const { index, bit } of cases) {
      const sides = pair()
      const sent = ok(sides.initiator.write(text(""#;
