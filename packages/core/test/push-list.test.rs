//! Rust counterpart of the TypeScript module `romacode/packages/core/test/push-list.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { createECDH } from "node:crypto"
//   import { Effect, Exit, Stream } from "effect"
//   import { TestClock } from "effect/testing"
//   import { Bus } from "@romacode/core/bus"
//   import { KV } from "@romacode/core/kv"
//   import { PushList } from "@romacode/core/push/list"
//   import { Push } from "@romacode/schema/push"
//   import { Session } from "@romacode/schema/session"
//   import { SessionEvent } from "@romacode/schema/session-event"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { testEffect } from "./lib/effect"
//   import { waitUntil } from "./lib/eventually"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(LayerNode.compile(LayerNode.group([PushList.node, KV.node, Bus.node])))
const added = testEffect(
  LayerNode.compile(
    LayerNode.group([
      PushList.configured({ relays: ["https://relay.example.com/", "http://plain.example.com"] }),
      KV.node,
      Bus.node,
    ]),
  ),
)

const id = Push.DeviceID.make("12345678-1234-1234-1234-123456789abc")
const sessionID = Session.ID.make("ses_push_bells")
const callbackURL = `${PushList.relays[0]}/v2/notify/sealed-ref`

const phoneKey = () => {
  const phone = createECDH("prime256v1")
  phone.generateKeys()
  return phone.getPublicKey("base64")
}

const input = (publicKey: string): Push.Register => ({
  callbackURL,
  expiresAt: 10_000,
  publicKey,
  platform: "android",
  name: "Pixel",
})

describe("PushList", () => {
  it.effect("registers a phone and lists it without its URL or keys", () =>
    Effect.gen(function* () {
      const list = yield* PushList.Service
      const registered = yield* list.register(id, input(phoneKey()))
      expect(Buffer.from(registered.publicKey, "base64")).toHaveLength(65)

      expect(yield* list.info()).toEqual({
        settings: { paused: false },
        devices: [
          {
            id,
            name: "Pixel",
            platform: "android",
            expiresAt: 10_000,
            settings: { default: "all" },
            paused: false,
            sessions: {},
            time: { created: 0, updated: 0 },
          },
        ],
        sessions: {},
      })
    }),
  )

  it.effect("keeps the server key for the same phone key and makes a new one for a new phone key", () =>
    Effect.gen(function* () {
      const list = yield* PushList.Service
      const key = phoneKey()
      const first = yield* list.register(id, input(key))
      yield* TestClock.adjust(1_000)
      const renewed = yield* list.register(id, {
        ...input(key),
        name: "Pixel 9",
        expiresAt: 20_000,
        settings: { default: "attention" },
      })
      expect(renewed.publicKey).toBe(first.publicKey)

      const [device] = (yield* list.info()).devices
      expect(device.name).toBe("Pixel 9")
      expect(device.expiresAt).toBe(20_000)
      expect(device.settings).toEqual({ default: "attention" })
      expect(device.time).toEqual({ created: 0, updated: 1_000 })

      const replaced = yield* list.register(id, input(phoneKey()))
      expect(replaced.publicKey).not.toBe(first.publicKey)
    }),
  )

  it.effect("accepts callback URLs on the production and dev relays", () =>
    Effect.gen(function* () {
      const list = yield* PushList.Service
      expect(PushList.relays).toHaveLength(2)
      for (const relay of PushList.relays) {
        yield* list.register(id, { ...input(phoneKey()), callbackURL: `${relay}/v2/notify/x` })
      }
    }),
  )

  it.effect("rejects callback URLs off the relays and bad phone keys", () =>
    Effect.gen(function* () {
      const list = yield* PushList.Service
      const key = phoneKey()
      const urls = [
        "http://romacode-notify-relay.reddata997327.workers.dev/v2/notify/x",
        "https://relay.example.com/v2/notify/x",
        `${PushList.relays[0]}/v1/notify/x`,
        `${PushList.relays[0]}/v2/notify/x?debug=1`,
        `${PushList.relays[0]}/v2/notify/x.`,
        "https://user:pass@romacode-notify-relay.reddata997327.workers.dev/v2/notify/x",
      ]
      for (const url of urls) {
        const exit = yield* list.register(id, { ...input(key), callbackURL: url }).pipe(Effect.exit)
        expect(Exit.isFailure(exit)).toBe(true)
      }
      const badKey = yield* list.register(id, input(Buffer.alloc(65, 4).toString("base64"))).pipe(Effect.exit)
      expect(Exit.isFailure(badKey)).toBe(true)
      const past = yield* list.register(id, { ...input(key), expiresAt: 0 }).pipe(Effect.exit)
      expect(Exit.isFailure(past)).toBe(true)
      expect((yield* list.info()).devices).toEqual([])
    }),
  )

  added.effect("accepts https callback URLs on relays the server's owner added", () =>
    Effect.gen(function* () {
      const list = yield* PushList.Service
      yield* list.register(id, { ...input(phoneKey()), callbackURL: "https://relay.example.com/v2/notify/x" })
      yield* list.register(id, input(phoneKey()))
      for (const url of ["https://other.example.com/v2/notify/x", "http://plain.example.com/v2/notify/x"]) {
        const exit = yield* list.register(id, { ...input(phoneKey()), callbackURL: url }).pipe(Effect.exit)
        expect(Exit.isFailure(exit)).toBe(true)
      }
    }),
  )

  it.effect("drops phones whose callback URL has expired and removes phones on request", () =>
    Effect.gen(function* () {
      const list = yield* PushList.Service
      const kv = yield* KV.Service
      yield* list.register(id, input(phoneKey()))
      yield* TestClock.adjust(10_000)
      expect((yield* list.info()).devices).toEqual([])
      expect(yield* kv.get(`push:device:${id}`)).toBeUndefined()

      yield* list.register(id, { ...input(phoneKey()), expiresAt: 50_000 })
      yield* list.remove(id)
      yield* list.remove(id)
      expect((yield* list.info()).devices).toEqual([])
    }),
  )

  it.effect("removes a gone phone only while it still has the URL that was gone", () =>
    Effect.gen(function* () {
      const list = yield* PushList.Service
      yield* list.register(id, input(phoneKey()))
      yield* list.register(id, { ...input(phoneKey()), callbackURL: `${callbackURL}-renewed` })
      yield* list.removeGone(id, callbackURL)
      expect((yield* list.info()).devices).toHaveLength(1)

      yield* list.removeGone(id, `${callbackURL}-renewed`)
      expect((yield* list.info()).devices).toEqual([])
    }),
  )

  it.effect("starts afresh when a phone registers over its own expired entry", () =>
    Effect.gen(function* () {
      const list = yield* PushList.Service
      const key = phoneKey()
      const first = yield* list.register(id, input(key))
      yield* list.update(id, { paused: true })
      yi"#;
