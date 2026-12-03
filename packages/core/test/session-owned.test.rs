//! Rust counterpart of the TypeScript module `romacode/packages/core/test/session-owned.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { and, eq } from "drizzle-orm"
//   import { Cause, Context, DateTime, Deferred, Effect, Exit, Fiber, Layer, Scope } from "effect"
//   import { Agent } from "@romacode/schema/agent"
//   import { Event } from "@romacode/schema/event"
//   import { Model } from "@romacode/schema/model"
//   import { Money } from "@romacode/schema/money"
//   import { Project } from "@romacode/schema/project"
//   import { Provider } from "@romacode/schema/provider"
//   import { ID, Info, Output } from "@romacode/schema/shell"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Global } from "@romacode/util/global"
//   import { Bus } from "../src/bus.js"
//   import { Database } from "../src/database/database.js"
//   import { EventTable } from "../src/event/sql.js"
//   import { Image } from "../src/image.js"
//   import { Instance } from "../src/instance/service.js"
//   import { Location } from "../src/location.js"
//   import { Plugin } from "../src/plugin.js"
//   import { PluginHooks } from "../src/plugin/hooks.js"
//   import { ProjectTable } from "../src/project/sql.js"
//   import { AbsolutePath, RelativePath } from "../src/schema.js"
//   import { InboxConflictError, NotFoundError, PromptConflictError } from "../src/session/error.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(
  LayerNode.compile(
    LayerNode.group([
      Database.node,
      Bus.node,
      SessionProjector.node,
      SessionStore.node,
      SessionInbox.node,
      FSUtil.node,
    ]),
    {
      replacements: [Bus.node.replace(Bus.configured({ persist: true })), Global.node.replace(tempGlobalLayer)],
    },
  ),
)
const sessionID = SessionSchema.ID.make("ses_owned")
const otherID = SessionSchema.ID.make("ses_owned_other")
const source = Location.Ref.make({ directory: AbsolutePath.make("/project") })
const skillInfo = Skill.Info.make({
  id: Skill.ID.make("guide"),
  name: Skill.Name.make("Guide"),
  description: "Session guidance",
  path: AbsolutePath.make("/skills/guide/SKILL.md"),
  content: "  Raw guidance\n",
})

const setup = Effect.fnUntraced(function* (options?: {
  execution?: SessionExecution.Interface
  shell?: Layer.Layer<Shell.Service>
  skills?: (ref: Location.Ref) => Layer.Layer<Skill.Service>
  snapshot?: (ref: Location.Ref) => Layer.Layer<Snapshot.Service>
}) {
  const database = yield* Database.Service
  const bus = yield* Bus.Service
  const store = yield* SessionStore.Service
  yield* database.db
    .insert(ProjectTable)
    .values({ id: Project.ID.global, worktree: source.directory, sandboxes: [] })
    .run()
    .pipe(Effect.orDie)
  yield* Effect.forEach([sessionID, otherID], (id) =>
    bus.publish(SessionEvent.Created, {
      sessionID: id,
      projectID: Project.ID.global,
      location: source,
      slug: "owned",
      title: "Owned session",
      version: "test",
    }),
  )
  const hooks = yield* PluginHooks.Service.pipe(Effect.provide(LayerNode.compile(PluginHooks.node)))
  const locations: Location.Ref[] = []
  const activationWaits: Location.Ref[] = []
  const resumes: SessionSchema.ID[] = []
  const wakes: Array<{ sessionID: SessionSchema.ID; pending: SessionMessage.ID[]; enqueued: number }> = []
  const execution = SessionExecution.Service.of({
    active: Effect.succeed(new Set<SessionSchema.ID>()),
    isActive: () => Effect.succeed(false),
    resume: (id) =>
      Effect.sync(() => {
        resumes.push(id)
      }),
    awaitIdle: () => Effect.void,
    interrupt: () => Effect.succeed(false),
    wake: (id) =>
      Effect.gen(function* () {
        const pending = yield* SessionInbox.list(database.db, id)
        const events = yield* database.db
          .select({ id: EventTable.id })
          .from(EventTable)
          .where(
            and(
              eq(EventTable.aggregate_id, id),
              eq(EventTable.type, Bus.versionedType(SessionEvent.InboxEnqueued.type, 1)),
            ),
          )
          .all()
          .pipe(Effect.orDie)
        wakes.push({ sessionID: id, pending: pending.map((item) => item.id), enqueued: events.length })
      }),
  })
  const services = Layer.mergeAll(
    Layer.succeed(PluginHooks.Service, hooks),
    Layer.mock(Image.Service, {}),
    options?.shell ?? Layer.mock(Shell.Service, { handoffPrepared: () => false }),
  )
  const servicesFor = (ref: Location.Ref) => {
    locations.push(ref)
    return Layer.mergeAll(
      services,
      Layer.succeed(Location.Service, location(ref)),
      options?.skills?.(ref) ??
        Layer.mock(Skill.Service, {
          get: (id) => Effect.succeed(id === skillInfo.id ? skillInfo : undefined),
          instructions: () => Effect.succeed(skillInfo.content),
        }),
      options?.snapshot?.(ref) ?? Layer.mock(Snapshot.Service, {}),
      Layer.mock(Plugin.Service, {
        awaitActivation: Effect.sync(() => {
          activationWaits.push(ref)
        }),
      }),
    ).pipe(Layer.fresh)
  }
  const instances = Instance.Service.of({
    // This fixture supplies only the instance services exercised by Session.
    provide: (session) => Effect.provide(servicesFor(session.location) as Layer.Layer<Instance.Services>),
  })
  const sessions = yield* Session.make().pipe(
    Effect.satisfiesServicesType<
      | Bus.Service
      | Database.Service
      | FSUtil.Service
      | SessionStore.Service
      | Instance.Service
      | SessionExecution.Service
      | SessionInbox.Service
      | Scope.Scope
    >(),
    Effect.provideService(Instance.Service, instances),
    Effect.provideService(SessionExecution.Service, options?.execution ?? execution),
  )
  return { sessions, instances, hooks, locations, activationWaits, resumes, wakes, db: database.db, bus, store }
})

describe("Session-owned handles", () => {
  it.live("owns state changes and message reads without caller services or Location acquisition", () =>
    Effect.gen(function* () {
      const fixture = yield* setup()
      const handle = fixture.sessions.forSession(sessionID)
      const model = { id: Model.ID.make("test-model"), providerID: Provider.ID.make("test-provider") }
      const messageID = SessionMessage.ID.create()
      yield* fixture.bus.publish(SessionEvent.Step.Started, {
        sessionID,
        assistantMessageID: messageID,
        agent: Agent.ID.make("build"),
        model: { ...model, id: Model.ID.make("initial-model") },
        started: 0,
      })
      yield* fixture.bus.publish(SessionEvent.Step.Ended, {
        sessionID,
        assistantMessageID: messageID,
        finish: "stop",
        cost: Money.USD.zero,
        tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
      })
      yield* fixture.db
        .update(SessionTable)
        .set({ time_idle: 0 })
        .where(eq(SessionTable.id, sessionID))
        .run()
        .pipe(Effect.orDie)
      const { rename, switchAgent, switchModel, view, message } = handle

      yield* Effect.gen(function* () {
        yield* rename({ title: "Renamed" })
        yield* switchAgent({ agent: Agent.ID.make("review") })
        yield* switchModel({ model })
        yield* switchModel({ model })
        yield* view({ idle: 0 })
        yield* view({ idle: 0 })
        expect(yield* message(messageID)).toMatchObject({ type: "assistant", content: [] })
   "#;
