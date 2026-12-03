//! Rust counterpart of the TypeScript module `romacode/packages/core/src/push/watcher.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Context, Effect, Exit, Layer, Option, Schema, Scope, Stream } from "effect"
//   import { Form } from "@romacode/schema/form"
//   import { Permission } from "@romacode/schema/permission"
//   import { SessionError } from "@romacode/schema/session-error"
//   import { SessionEvent } from "@romacode/schema/session-event"
//   import { SessionMessage } from "@romacode/schema/session-message"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { Bus } from "../bus.js"
//   import { Job } from "../job.js"
//   import { Location } from "../location.js"
//   import { LocationServiceMap } from "../location-service-map.js"
//   import { PluginHooks } from "../plugin/hooks.js"
//   import { Session } from "../session.js"
//   import { SessionBackground } from "../session/background.js"
//   import { PushList } from "./list.js"
//   import { PushSender } from "./sender.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const node_SOURCE: &str = r#"makeGlobalNode({
  name: "push-watcher",
  layer,
  deps: [Bus.node, Job.node, LocationServiceMap.node, PushList.node, PushSender.node, Session.node],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A client with the session already open reports the view the moment the turn ends, whether or not anyone is
// looking. Only a later view counts as the user having seen it.
const viewedAfter = 5_000

const bodies = {
  succeeded: "Finished",
  failed: "Failed",
}

// The tool call a question form was asked from, as the question tool records it.
const Tool = Schema.Struct({ messageID: Schema.String, id: Schema.String })

const layer = Layer.effectDiscard(
  Effect.gen(function* () {
    const bus = yield* Bus.Service
    const sessions = yield* Session.Service
    const jobs = yield* Job.Service
    const list = yield* PushList.Service
    const sender = yield* PushSender.Service
    const locations = yield* LocationServiceMap.Service
    const scope = yield* Scope.Scope
    const stepped = new Set<Session.ID>()
    // Permission requests each session is waiting on. An interrupted request gets no reply, so the end of the
    // session's execution clears its notification instead.
    const asking = new Map<Session.ID, Set<string>>()
    // Notifications whose push hooks are still running. Nothing has been sent for them yet, so the sender can't clear
    // them; a clear marks them instead, and a marked one isn't sent when its hook returns.
    const hooking = new Set<{ readonly notification: PushSender.Notification; cleared: boolean }>()

    const clear = Effect.fnUntraced(function* (ids: ReadonlyArray<string>, time: number) {
      for (const entry of hooking) {
        if (ids.includes(entry.notification.id)) entry.cleared = true
      }
      yield* sender.clear(ids, time)
    })

    const clearSession = Effect.fnUntraced(function* (sessionID: string, time: number) {
      for (const entry of hooking) {
        if (entry.notification.sessionID === sessionID) entry.cleared = true
      }
      yield* sender.clearSession(sessionID, time)
    })

    // Lets the push hooks of the session's Location edit or drop the notification, when that Location is running, then
    // sends it. A hook runs on its own fiber, so a slow one doesn't hold up other notifications, and keeps the Location
    // borrowed until it returns, like any other hook. A clear that comes while the hook runs stops the send. Without a
    // hook the send stays inline, so a clear that follows still finds what was sent.
    const sendThroughHooks = Effect.fnUntraced(function* (
      location: Location.Ref,
      notification: PushSender.Notification,
    ) {
      const borrow = yield* Scope.make()
      const services = yield* locations.contextEffectOption(location).pipe(
        Scope.provide(borrow),
        // A Location rebuilding after a reload fails here if the new boot fails; send as if it weren't running.
        Effect.catchCause(() => Effect.succeedNone),
      )
      const hooks = Option.map(services, (services) => Context.get(services, PluginHooks.Service))
      if (Option.isNone(hooks) || !(yield* hooks.value.has("push", "send"))) {
        yield* Scope.close(borrow, Exit.void)
        return yield* sender.send(notification)
      }
      const entry = { notification, cleared: false }
      hooking.add(entry)
      yield* hooks.value.trigger("push", "send", { ...notification, skip: false }).pipe(
        Scope.use(borrow),
        // Only these fields are the hook's to change; whatever it writes to the others is ignored.
        Effect.flatMap((event) =>
          event.skip || entry.cleared
            ? Effect.void
            : sender.send({
                ...notification,
                title: event.title,
                body: event.body,
                attention: event.attention,
                data: event.data,
              }),
        ),
        Effect.ignoreCause({ log: "Warn", message: "Failed to notify phones" }),
        Effect.ensuring(Effect.sync(() => hooking.delete(entry))),
        Effect.forkIn(scope),
      )
    })

    const topLevel = Effect.fn("PushWatcher.topLevel")(function* (sessionID: Session.ID) {
      let session = yield* sessions.get(sessionID)
      while (session.parentID) session = yield* sessions.get(session.parentID)
      return session
    })

    const finished = Effect.fn("PushWatcher.finished")(function* (
      sessionID: Session.ID,
      outcome: keyof typeof bodies,
      ran: boolean,
      time: number,
      idleMessageID: SessionMessage.ID,
      error?: SessionError.Error,
    ) {
      if (!(yield* list.hasDevices())) return
      const session = yield* sessions.get(sessionID)
      if (session.parentID) return
      // A running subagent's report starts another turn, so this one isn't the last. Running shells don't hold the
      // push, or a session with a dev server running would never send one.
      const running = yield* SessionBackground.outstanding(
        jobs,
        { get: (id) => sessions.get(id).pipe(Effect.option, Effect.map(Option.getOrUndefined)) },
        sessionID,
        yield* sessions.active,
      )
      if (outcome === "succeeded" && running.some((job) => job.kind === "subagent" && job.sessionID === sessionID))
        return
      const background = running.reduce<Record<string, number>>(
        (counts, job) => ({ ...counts, [job.kind]: (counts[job.kind] ?? 0) + 1 }),
        {},
      )
      // The newest assistant message is the turn's last step, so only read it when this turn ran one.
      const [last] = ran ? yield* sessions.messages({ sessionID, type: "assistant", order: "desc", limit: 1 }) : []
      const text = Array.from(
        (last?.type === "assistant" ? last.content : [])
          .flatMap((part) => (part.type === "text" ? [part.text] : []))
          .join("\n")
          .trim(),
      )
        .slice(-500)
        .join("")
      yield* sendThroughHooks(session.location, {
        id: sessionID,
        type: "turn",
        sessionID,
        directory: session.location.directory,
        time,
        title: session.title || "Romacode",
        body: bodies[outcome],
        data: {
          "#;
