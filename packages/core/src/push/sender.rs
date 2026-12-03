//! Rust counterpart of the TypeScript module `romacode/packages/core/src/push/sender.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Context, Effect, Layer, Option, Schema, Scope } from "effect"
//   import { FetchHttpClient, HttpClient, HttpClientRequest } from "effect/http"
//   import type { Push } from "@romacode/schema/push"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { httpClient } from "@romacode/util/effect/app-node-platform"
//   import { KV } from "../kv.js"
//   import { PushCrypto } from "./crypto.js"
//   import { PushList } from "./list.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Notification {
    pub id: String,
    pub type: String /* "turn" | "form" | "permission" | "plugin" */,
    pub sessionID: String,
    pub directory: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub send: String /* (notification: Notification) => Effect.Effect<void> */,
    pub clear: String /* (ids: ReadonlyArray<string>, time: number) => Effect.Effect<void> */,
    pub clearSession: String /* (sessionID: string, time: number) => Effect.Effect<void> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const message_SOURCE: &str = r#"(notification: Notification) => {
  const chars = Array.from(notification.body)
  const body = chars.length > maxBodyChars ? chars.slice(0, maxBodyChars - 1).join("") + "…" : notification.body
  const make = (data: Push.Data, directory?: string) =>
    JSON.stringify({
      v: 1,
      type: notification.type,
      id: notification.id,
      time: notification.time,
      sessionID: notification.sessionID,
      directory,
      ...(notification.attention && { attention: true }),
      title: notification.title,
      body,
      data,
    })
  const over: Over = (data) => Buffer.byteLength(make(data, notification.directory), "utf8") - maxMessageBytes
  const data = steps.reduce((data, step) => (over(data) > 0 ? step(data, over) : data), notification.data)
  if (over(data) <= 0) return make(data, notification.directory)
  return make({
    requestID: data.requestID,
    formID: data.formID,
    replySessionID: data.replySessionID,
    kind: data.kind,
    fieldCount: data.fieldCount,
    decisions: data.decisions,
    outcome: data.outcome,
    messageID: data.messageID,
    idleMessageID: data.idleMessageID,
    background: data.background,
    truncated: true,
  })
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const level_SOURCE: &str = r#"(device: PushList.Stored, sessions: Record<string, Push.Bell>, sessionID: string) =>
  device.sessions[sessionID]?.level ?? sessions[sessionID]?.level ?? device.settings.default"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"makeGlobalNode({ service: Service, layer, deps: [PushList.node, KV.node, httpClient] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"ms since the epoch. */
  readonly time: number
  readonly title: string
  readonly body: string
  readonly data: Push.Data
  /** True when the notification needs the person. Phones at the `attention` level get only these. */
  readonly attention: boolean
}





const maxMessageBytes = 2600
const maxBodyChars = 200
const attempts = 3
// Which phones were sent a notification, so a clear goes only to them.
const Sent = Schema.Struct({ sessionID: Schema.String, devices: Schema.Array(Schema.String) })
const decodeSent = Schema.decodeUnknownOption(Sent)
const sentKey = (id: string) => `push:sent:${id}`
const sentPrefix = "push:sent:"

/**
 * Drops characters from the end of `text` until its JSON is at least `bytes` shorter, then adds "…". Undefined when
 * nothing is left.
 */
const shorten = (text: string, bytes: number) => {
  const chars = Array.from(text)
  let dropped = 0
  while (chars.length > 0 && dropped < bytes + 3) {
    dropped += Buffer.byteLength(JSON.stringify(chars.pop()), "utf8") - 2
  }
  if (chars.length === 0) return undefined
  return chars.join("") + "…"
}

type Over = (data: Push.Data) => number
/** One cut, applied while the message is still too big. */
type Step = (data: Push.Data, over: Over) => Push.Data

/** Keeps resources in order while they fit. The first that doesn't is shortened if that fits, and the rest are dropped. */
const cutResources: Step = (data, over) => {
  const all = data.resources
  if (!all) return data
  const cut = (kept: ReadonlyArray<string>): Push.Data => ({
    ...data,
    resources: kept,
    ...(kept.length < all.length && { resourceCount: all.length }),
    truncated: true,
  })
  const kept: string[] = []
  for (const item of all) {
    const bytes = over(cut([...kept, item]))
    if (bytes > 0) {
      const short = shorten(item, bytes)
      return cut(short === undefined ? kept : [...kept, short])
    }
    kept.push(item)
  }
  return cut(kept)
}

/** A cut to the form's field. `change` returns undefined when it has nothing to cut. */
const cutField =
  (change: (field: Push.Field, over: (field: Push.Field) => number) => Push.Field | undefined): Step =>
  (data, over) => {
    const [field] = data.fields ?? []
    const cut = (field: Push.Field): Push.Data => ({ ...data, fields: [field], truncated: true })
    const next = field && change(field, (field) => over(cut(field)))
    return next ? cut(next) : data
  }

// In the order of specs/v2/push.md: bulk goes before small facts.
const steps: ReadonlyArray<Step> = [
  (data) => (data.inlineReply ? { ...data, inlineReply: undefined, truncated: true } : data),
  (data) => (data.text === undefined ? data : { ...data, text: undefined, truncated: true }),
  (data, over) => {
    if (data.error?.message === undefined) return data
    const marked: Push.Data = { ...data, truncated: true }
    return { ...marked, error: { ...data.error, message: shorten(data.error.message, over(marked)) } }
  },
  cutResources,
  cutField((field) =>
    field.options?.some((option) => option.description !== undefined)
      ? { ...field, options: field.options.map((option) => ({ label: option.label, value: option.value })) }
      : undefined,
  ),
  cutField((field, over) =>
    field.description === undefined ? undefined : { ...field, description: shorten(field.description, over(field)) },
  ),
]

/**
 * The JSON the phone decrypts, cut so the box stays within the relay's limit. Anything cut or left out of `data` sets
 * `truncated: true`. Ids, the title and the body are never cut. The format is described in specs/v2/push.md.
 */
const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const list = yield* PushList.Service
    const kv = yield* KV.Service
    const http = yield* HttpClient.HttpClient
    const scope = yield* Scope.Scope

    // The relay delivers a silent box without an alert: it only wakes the app.
    const post = (url: string, box: string, silent: boolean) =>
      http
        .execute(HttpClientRequest.post(url).pipe(HttpClientRequest.bodyJsonUnsafe(silent ? { box, silent } : { box })))
        .pipe(
          Effect.flatMap((response) => response.text.pipe(Effect.ignore, Effect.as(response.status))),
          Effect.timeout("10 seconds"),
          Effect.provideService(FetchHttpClient.RequestInit, { redirect: "manual" }),
          Effect.provideService(HttpClient.TracerDisabledWhen, () => true),
          Effect.orElseSucceed(() => undefined),
        )

    const push = Effect.fn("PushSender.push")(function* (device: PushList.Stored, text: string, silent: boolean) {
      const box = PushCrypto.seal(device.secret, device.id, text)
      for (let attempt = 1; attempt <= attempts; attempt++) {
        const status = yield* post(device.callbackURL, box, silent)
        if (status === 404 || status === 410) return yield* list.removeGone(device.id, device.callbackURL)
        if (status !== undefined && status < 300) return
        if (status !== undefined && status < 500)
          return yield* Effect.logWarning("relay rejected a push notification", { deviceID: device.id, status })
        if (attempt < attempts) yield* Effect.sleep("1 second")
      }
      yield* Effect.logWarning("gave up sending a push notification", { deviceID: device.id, attempts })
    })

    const getSent = Effect.fn("PushSender.getSent")(function* (id: string) {
      return Option.getOrUndefined(decodeSent(yield* kv.get(sentKey(id))))
    })

    const deliver = Effect.fn("PushSender.deliver")(function* (notification: Notification) {
      const targets = yield* list.targets()
      if (targets.settings.paused) return
      const devices = targets.devices.filter((device) => {
        if (device.paused) return false
        const wanted = level(device, targets.sessions, notification.sessionID)
        if (wanted === "none") return false
        if (wanted === "attention" && !notification.attention) return false
        return true
      })
      if (devices.length === 0) return
      const pr"#;
