//! Rust counterpart of the TypeScript module `romacode/packages/core/src/push/list.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Clock, Context, Effect, Layer, Option, Schema, Semaphore, Stream } from "effect"
//   import { Push } from "@romacode/schema/push"
//   import type { Session } from "@romacode/schema/session"
//   import { SessionEvent } from "@romacode/schema/session-event"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { Bus } from "../bus.js"
//   import { KV } from "../kv.js"
//   import { PushCrypto } from "./crypto.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Stored = String; // original interface had only unsupported members
pub const Stored_SOURCE: &str = r#"Schema.Struct({
  id: Push.DeviceID,
  name: Schema.String,
  platform: Push.Platform,
  callbackURL: Schema.String,
  expiresAt: Push.Time,
  phoneKey: Schema.String,
  serverKey: Schema.String,
  secret: Schema.String,
  settings: Push.DeviceSettings,
  sessions: Schema.Record(Schema.String, Push.Bell),
  paused: Schema.Boolean,
  createdAt: Push.Time,
  updatedAt: Push.Time,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default)]
pub struct InvalidError {
}

impl InvalidError {
}
#[derive(Debug, Clone, Default)]
pub struct NotFoundError {
}

impl NotFoundError {
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub register: String /* (id: Push.DeviceID, input: Push.Register) => Effect.Effect<Push.Registered, InvalidError> */,
    pub remove: String /* (id: Push.DeviceID) => Effect.Effect<void> */,
    pub removeGone: String /* (id: Push.DeviceID, callbackURL: string) => Effect.Effect<void> */,
    pub hasDevices: String /* () => Effect.Effect<boolean> */,
    pub update: String /* (id: Push.DeviceID, patch: Push.DevicePatch) => Effect.Effect<Push.Device, NotFoundError> */,
    pub setDeviceBell: String /* ( */,
    pub id: String /* Push.DeviceID, */,
    pub sessionID: String /* Session.ID, */,
    pub bell: String /* Push.Bell, */,
    pub removeDeviceBell: String /* (id: Push.DeviceID, sessionID: Session.ID) => Effect.Effect<void, NotFoundError> */,
    pub setSessionBell: String /* (sessionID: Session.ID, bell: Push.Bell) => Effect.Effect<Push.Bell, InvalidError> */,
    pub removeSessionBell: String /* (sessionID: Session.ID) => Effect.Effect<void> */,
    pub setSettings: String /* (settings: Push.Settings) => Effect.Effect<Push.Settings, InvalidError> */,
    pub info: String /* () => Effect.Effect<Push.Info> */,
    pub targets: String /* () => Effect.Effect<Targets> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Targets {
    pub settings: String /* Push.Settings */,
    pub devices: Vec<String /* readonly Stored */>,
    pub sessions: String /* Record<string, Push.Bell> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const relays_SOURCE: &str = r#"["https://romacode-notify-relay.reddata997327.workers.dev", "https://notify.dev.github.com/reddata997327/romacode"]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Options_SOURCE: &str = r#"Schema.Struct({
  /** More relay origins to allow, for phone apps that run their own relay. Never read from project config. */
  relays: Schema.optional(Schema.Array(Schema.String)),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Options = String /* typeof Options.Type */; // original: type Options = typeof Options.Type
pub const toDevice_SOURCE: &str = r#"(stored: Stored): Push.Device => ({
  id: stored.id,
  name: stored.name,
  platform: stored.platform,
  expiresAt: stored.expiresAt,
  settings: stored.settings,
  paused: stored.paused,
  sessions: stored.sessions,
  time: { created: stored.createdAt, updated: stored.updatedAt },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn configured(_options: Options) {
    // return makeGlobalNode({ service: Service, layer: Layer.effect(Service, make(options)), deps: [Bus.node, KV.node] })
}
pub const node_SOURCE: &str = r#"configured()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#") {
  override get message() {
    return this.reason
  }
}

) {
  override get message() {
    return `No phone registered with ID ${this.id}.`
  }
}







const deviceKey = (id: Push.DeviceID) => `push:device:${id}`
const devicePrefix = "push:device:"
const settingsKey = "push:settings"
const sessionKey = (sessionID: string) => `push:session:${sessionID}`
const sessionPrefix = "push:session:"

const decodeStored = Schema.decodeUnknownOption(Stored)
const decodeSettings = Schema.decodeUnknownOption(Push.Settings)
const decodeBell = Schema.decodeUnknownOption(Push.Bell)

/** The production and dev notification relays, the origins a phone's callback URL may be on by default. */
// The token is base64url, the only characters the relay routes.
const notifyPath = /^\/v2\/notify\/[A-Za-z0-9_-]+$/

const validURL = (callbackURL: string, allowed: ReadonlyArray<string>) => {
  const url = URL.parse(callbackURL)
  if (!url || url.href !== callbackURL) return false
  if (url.protocol !== "https:") return false
  if (url.username || url.password || url.search || url.hash) return false
  if (!allowed.includes(url.origin)) return false
  return notifyPath.test(url.pathname)
}

const liveBells = (bells: Record<string, Push.Bell>, now: number) => {
  const live: Record<string, Push.Bell> = {}
  for (const [sessionID, bell] of Object.entries(bells)) {
    if (bell.until !== undefined && bell.until <= now) continue
    live[sessionID] = bell
  }
  return live
}

const make = (options?: Options) =>
  Effect.gen(function* () {
    const kv = yield* KV.Service
    const bus = yield* Bus.Service
    const lock = Semaphore.makeUnsafe(1)
    // Compared as origins, so an entry written with a trailing slash still matches.
    const allowed = [...relays, ...(options?.relays ?? []).flatMap((relay) => URL.parse(relay)?.origin ?? [])]

    const changed = bus.publish(Push.Event.Updated, {}, { global: true }).pipe(Effect.asVoid)

    const scan = Effect.fn("PushList.scan")((prefix: string) => KV.scanAll(kv, prefix, 1000))

    const readDevice = Effect.fn("PushList.readDevice")(function* (id: Push.DeviceID) {
      return decodeStored(yield* kv.get(deviceKey(id)))
    })

    const readDevices = Effect.fn("PushList.readDevices")(function* (now: number) {
      const devices: Stored[] = []
      for (const entry of yield* scan(devicePrefix)) {
        const stored = decodeStored(entry.value)
        if (Option.isNone(stored) || stored.value.expiresAt <= now) {
          yield* kv.remove(entry.key)
          continue
        }
        const sessions = liveBells(stored.value.sessions, now)
        if (Object.keys(sessions).length === Object.keys(stored.value.sessions).length) {
          devices.push(stored.value)
          continue
        }
        const cleaned = { ...stored.value, sessions }
        yield* kv.set(entry.key, cleaned)
        devices.push(cleaned)
      }
      return devices
    })

    const readSettings = Effect.fn("PushList.readSettings")(function* (now: number) {
      const settings = decodeSettings(yield* kv.get(settingsKey))
      if (Option.isNone(settings)) return { paused: false } satisfies Push.Settings
      if (settings.value.until === undefined || settings.value.until > now) return settings.value
      yield* kv.remove(settingsKey)
      return { paused: false } satisfies Push.Settings
    })

    const readSessionBells = Effect.fn("PushList.readSessionBells")(function* (now: number) {
      const bells: Record<string, Push.Bell> = {}
      for (const entry of yield* scan(sessionPrefix)) {
        const bell = decodeBell(entry.value)
        if (Option.isNone(bell) || (bell.value.until !== undefined && bell.value.until <= now)) {
          yield* kv.remove(entry.key)
          continue
        }
        bells[entry.key.slice(sessionPrefix.length)] = bell.value
      }
      return bells
    })

    const register = Effect.fn("PushList.register")(function* (id: Push.DeviceID, input: Push.Register) {
      const now = yield* Clock.currentTimeMillis
      if (!validURL(input.callbackURL, allowed))
        return yield* new InvalidError({ reason: "callbackURL must be a /v2/notify/ URL on a notification relay" })
      if (input.expiresAt <= now) return yield* new InvalidError({ reason: "expiresAt must be in the future" })

      const existing = Option.filter(yield* readDevice(id), (stored) => stored.expiresAt > now)
      const settings =
        input.settings ?? Option.getOrUndefined(existing)?.settings ?? ({ default: "all" } satisfies Push.DeviceSettings)
      if (Option.isSome(existing) && existing.value.phoneKey === input.publicKey) {
        yield* kv.set(deviceKey(id), {
          ...existing.value,
          name: input.name,
          platform: input.platform,
          callbackURL: input.callbackURL,
          expiresAt: input.expiresAt,
          settings,
          updatedAt: now,
        })
        yield* changed
        return { publicKey: existing.value.serverKey }
      }

      const agreement = PushCrypto.agree(PushCrypto.newServerKey(), input.publicKey, id)
      if (Option.isNone(agreement))
        return yield* new InvalidError({ reason: "publicKey must be a base64 uncompressed P-256 public key" })
      const stored: Stored = {
        id,
        name: input.name,
        platform: input.platform,
        callbackURL: input.callbackURL,
        expiresAt: input.expiresAt,
        phoneKey: input.publicKey,
        serverKey: agreement.value.serverKey,
        secret: agreement.value.secret,
        settings,
        sessions: Option.isSome(existing) ? existing.value.sessions : {},
        paused: Option.isSome(existing) ? existing.value.paused : false,
        createdAt: Option.isSome(existing) ? existing.value.createdAt : now,
        updatedAt: now,
      }
      yield* kv.set(deviceKey(id), stored)
      yield* changed
      return { publicKey: stored.serverKey }
    })

    const remove = Effect.fn("PushList.remove")(function* (id: Push.DeviceID) {
      if ("#;
