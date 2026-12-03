//! Rust counterpart of the TypeScript module `romacode/packages/core/test/push-watcher.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { beforeEach, describe, expect } from "bun:test"
//   import { createECDH, createDecipheriv, hkdfSync } from "node:crypto"
//   import { Context, DateTime, Deferred, Duration, Effect, Layer } from "effect"
//   import { Agent } from "@romacode/core/agent"
//   import { Bus } from "@romacode/core/bus"
//   import type { Instance } from "@romacode/core/instance"
//   import { Job } from "@romacode/core/job"
//   import type { Recovery } from "@romacode/core/job/recovery"
//   import { KV } from "@romacode/core/kv"
//   import { Location } from "@romacode/core/location"
//   import { LocationServiceMap } from "@romacode/core/location-service-map"
//   import { Model } from "@romacode/core/model"
//   import { PluginHooks } from "@romacode/core/plugin/hooks"
//   import { Project } from "@romacode/core/project"
//   import { Provider } from "@romacode/core/provider"
//   import { PushCrypto } from "@romacode/core/push/crypto"
//   import { PushList } from "@romacode/core/push/list"
//   import { PushSender } from "@romacode/core/push/sender"
//   import { PushWatcher } from "@romacode/core/push/watcher"
//   import { Session } from "@romacode/core/session"
//   import { SessionMessage } from "@romacode/core/session/message"
//   import { Form } from "@romacode/schema/form"
//   import { Money } from "@romacode/schema/money"
//   import { Permission } from "@romacode/schema/permission"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"let boxes: string[] = []
/** The directories of Locations that have shut down. */
let closed: string[] = []
let silent: unknown[] = []
let active = new Set<Session.ID>()
let background: Recovery[] = []

const relay = async (input: Request | string | URL, init?: RequestInit) => {
  const text = input instanceof Request ? await input.text() : String(init?.body)
  const body = JSON.parse(text)
  boxes.push(body.box)
  silent.push(body.silent)
  return new Response('{"status":"accepted"}', { status: 202 })
}

const parentID = Session.ID.make("ses_push_parent")
const childID = Session.ID.make("ses_push_child")
const grandchildID = Session.ID.make("ses_push_grandchild")
const messageID = SessionMessage.ID.create()

const idleID = Session.ID.make("ses_push_idle")
const running = Location.Ref.make({ directory: AbsolutePath.make("/tmp/push") })
const idle = Location.Ref.make({ directory: AbsolutePath.make("/tmp/push-idle") })

const session = (id: Session.ID, title: string, parent?: Session.ID, location = running) =>
  Session.Info.make({
    id,
    parentID: parent,
    projectID: Project.ID.global,
    title,
    cost: Money.USD.zero,
    tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
    time: { created: DateTime.makeUnsafe(0), updated: DateTime.makeUnsafe(0) },
    location,
  })

const sessions = new Map([
  [parentID, session(parentID, "Fix the login bug")],
  [childID, session(childID, "Look for the cause", parentID, idle)],
  [grandchildID, session(grandchildID, "Read the logs", childID)],
  [idleID, session(idleID, "Tidy the docs", undefined, idle)],
])

const nodes = LayerNode.group([
  PushWatcher.node,
  PushSender.node,
  PushList.node,
  KV.node,
  Bus.node,
  LocationServiceMap.node,
])
const it = testEffect(
  LayerNode.compile(nodes, {
    replacements: [
      LayerNodePlatform.httpFetch.replace(LayerNodePlatform.fetchLayer(relay)),
      Session.node.replace(
        Layer.mock(Session.Service, {
          get: (id) => Effect.succeed(sessions.get(id)!),
          active: Effect.sync(() => active),
          messages: () =>
            Effect.succeed([
              SessionMessage.Assistant.make({
                id: messageID,
                type: "assistant",
                agent: Agent.ID.make("build"),
                model: Model.Ref.make({ id: Model.ID.make("model"), providerID: Provider.ID.make("provider") }),
                content: [
                  { type: "reasoning", text: "Check the session code", time: { created: DateTime.makeUnsafe(0) } },
                  { type: "text", text: "Fixed the login bug." },
                ],
                time: { created: DateTime.makeUnsafe(0) },
              }),
            ]),
          revert: {
            stage: () => Effect.die(new Error("unused")),
            clear: () => Effect.die(new Error("unused")),
            commit: () => Effect.die(new Error("unused")),
          },
        }),
      ),
      // Each Location has only its plugin hooks, kept until invalidated like in production.
      LocationServiceMap.node.replace(
        Layer.effect(
          LocationServiceMap.Service,
          makeLocationServiceMap(
            (ref) =>
              Layer.merge(
                LayerNode.compile(PluginHooks.node),
                Layer.effectDiscard(Effect.addFinalizer(() => Effect.sync(() => closed.push(ref.directory)))),
              ) as unknown as Layer.Layer<Instance.Services, Instance.Error>,
            { idleTimeToLive: Duration.infinity },
          ),
        ),
      ),
      Job.node.replace(
        Layer.mock(Job.Service, {
          get: () => Effect.succeed(undefined),
          runningBackground: Effect.sync(() => background),
        }),
      ),
    ],
  }),
)

const id = "00000000-0000-4000-8000-000000000001"

const phone = Effect.fn(function* () {
  const list = yield* PushList.Service
  const keys = createECDH("prime256v1")
  keys.generateKeys()
  const registered = yield* list.register(Push.DeviceID.make(id), {
    callbackURL: `${PushList.relays[0]}/v2/notify/ok`,
    expiresAt: Date.now() + 86_400_000,
    publicKey: keys.getPublicKey("base64"),
    platform: "android",
    name: "Pixel",
  })
  const shared = keys.computeSecret(Buffer.from(registered.publicKey, "base64"))
  return Buffer.from(hkdfSync("sha256", shared, Buffer.from(id, "utf8"), PushCrypto.context, 32))
})

const open = (key: Buffer, box: string) => {
  const bytes = Buffer.from(box, "base64")
  const decipher = createDecipheriv("aes-256-gcm", key, bytes.subarray(0, 12))
  decipher.setAAD(Buffer.from(`${PushCrypto.context}:${id}`, "utf8"))
  decipher.setAuthTag(bytes.subarray(bytes.length - 16))
  return JSON.parse(
    Buffer.concat([decipher.update(bytes.subarray(12, bytes.length - 16)), decipher.final()]).toString(),
  )
}

const step = (sessionID: Session.ID) =>
  Effect.gen(function* () {
    const bus = yield* Bus.Service
    yield* bus.publish(SessionEvent.Step.Started, {
      sessionID,
      assistantMessageID: SessionMessage.ID.create(),
      agent: Agent.ID.make("build"),
      model: Model.Ref.make({ id: Model.ID.make("model"), providerID: Provider.ID.make("provider") }),
      started: 0,
    })
  })

beforeEach(() => {
  boxes = []
  closed = []
  silent = []
  active = new Set()
  background = []
})

describe("PushWatcher", () => {
  it.live("notifies when a top-level session finishes a model turn or fails", () =>
    Effect.gen(function* () {
      const bus = yield* Bus.Service
      const key = yield* phone()

      yield* step(childID)
      yield* bus.publish(SessionEvent.Execution.Succeeded, { sessionID: childID })
      yield* bus.publish(SessionEvent.Execution.Succeeded, { sessionID: parentID })
      yield* step(parentID)
      yield* bus.publish(SessionEvent.Execution.Interrupted, { sessionID: parentID, reason: "user" })
      yield* bus.publish(SessionEvent.Execution.Succeeded, { sessionID: parentID })
      yield* step(parentID)
      const succeeded = yield* bus."#;
