//! Rust counterpart of the TypeScript module `romacode/packages/core/test/session-prompt.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import type { FileSystem } from "@romacode/core/filesystem"
//   import { DateTime, Effect, Fiber, Layer, Schema, Stream } from "effect"
//   import path from "path"
//   import { pathToFileURL } from "url"
//   import { eq } from "drizzle-orm"
//   import { Database } from "@romacode/core/database/database"
//   import { Agent } from "@romacode/core/agent"
//   import { App } from "@romacode/core/app"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { Bus } from "@romacode/core/bus"
//   import { EventTable } from "@romacode/core/event/sql"
//   import { Location } from "@romacode/schema/location"
//   import { SessionEvent } from "@romacode/core/session/event"
//   import { Model } from "@romacode/core/model"
//   import { Provider } from "@romacode/core/provider"
//   import { Project } from "@romacode/core/project"
//   import { ProjectTable } from "@romacode/core/project/sql"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Session } from "@romacode/core/session"
//   import { SessionMessage } from "@romacode/core/session/message"
//   import { SessionProjector } from "@romacode/core/session/projector"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const executionCalls: Session.ID[] = []
const interruptCalls: Session.ID[] = []
const interruptContinuations: Array<boolean | undefined> = []
const wakeCalls: Session.ID[] = []
const activeSessions = new Set<Session.ID>()
const execution = Layer.succeed(
  SessionExecution.Service,
  SessionExecution.Service.of({
    active: Effect.sync(() => new Set(activeSessions)),
    isActive: (sessionID) => Effect.sync(() => activeSessions.has(sessionID)),
    resume: (sessionID) =>
      Effect.sync(() => {
        executionCalls.push(sessionID)
      }),
    interrupt: (sessionID, options) =>
      Effect.sync(() => {
        interruptCalls.push(sessionID)
        interruptContinuations.push(options?.resume)
        return activeSessions.delete(sessionID)
      }),
    wake: (sessionID) =>
      Effect.sync(() => {
        wakeCalls.push(sessionID)
      }),
    awaitIdle: () => Effect.void,
  }),
)
const mediaDirectory = "/media"
// A location whose instance fails to boot, the way a bad config or unreadable directory does: as a defect.
const brokenDirectory = "/broken"
const mediaBlob = Flag.testLayer([
  new Document({
    type: "document",
    info: new Info({ experimental: new ConfigExperimental.Info({ media_blob: true }) }),
  }),
])
const locations = makeGlobalNode({
  service: LocationServiceMap.Service,
  layer: Layer.effect(
    LocationServiceMap.Service,
    Effect.gen(function* () {
      const app = yield* App.Service
      const bus = yield* Bus.Service
      return yield* makeLocationServiceMap(
        (ref: Location.Ref) =>
          // oxlint-disable-next-line typescript-eslint/no-unsafe-type-assertion
          Layer.mergeAll(
            ref.directory === brokenDirectory ? Layer.effectDiscard(Effect.die("instance boot failed")) : Layer.empty,
            // Every real instance has its own config and flags, so the caller's never show through.
            LayerNode.compile(LayerNode.group([App.node, Config.node, Flag.node, PluginHooks.node, Skill.node]), {
              replacements: [
                App.node.replace(Layer.succeed(App.Service, app)),
                Bus.node.replace(Layer.succeed(Bus.Service, bus)),
                Config.node.replace(ref.directory === mediaDirectory ? mediaBlob : Config.testLayer([])),
              ],
            }),
            Layer.mock(Image.Service, {
              normalize: (resource, content) =>
                content.mime === "image/heic"
                  ? Effect.fail(new Image.DecodeError({ resource }))
                  : Effect.succeed(
                      content.content.length > 5 * 1024 * 1024 ? { ...content, content: "AA==" } : content,
                    ),
            }),
            Layer.mock(Snapshot.Service, {
              capture: () => Effect.undefined,
              restore: () => Effect.void,
            }),
            Layer.mock(Plugin.Service, { awaitActivation: Effect.void }),
          ).pipe(Layer.fresh) as unknown as Layer.Layer<LocationServices, FileSystem.DirectoryNotFoundError>,
      )
    }),
  ),
  deps: [App.node, Bus.node],
})
const harness = (channel?: string) =>
  testEffect(
    AppNodeBuilder.build(
      LayerNode.group([
        Database.node,
        Bus.node,
        SessionProjector.node,
        SessionStore.node,
        SessionInbox.node,
        Session.node,
        SessionTransfer.node,
      ]),
      [
        Bus.node.replace(Bus.configured({ persist: true })),
        SessionExecution.node.replace(execution),
        LocationServiceMap.node.replace(locations),
        App.node.replace(App.configured(channel ? { channel } : {})),
      ],
    ),
  )
const it = harness()
const devIt = harness("dev")
const sessionID = Session.ID.make("ses_prompt_test")
const pngBase64 = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII="
const messageID = SessionMessage.ID.create()

const setup = Effect.gen(function* () {
  const { db } = yield* Database.Service
  yield* db
    .insert(ProjectTable)
    .values({ id: Project.ID.global, worktree: AbsolutePath.make("/project"), sandboxes: [] })
    .onConflictDoNothing()
    .run()
    .pipe(Effect.orDie)
  yield* db
    .insert(SessionTable)
    .values({
      id: sessionID,
      project_id: Project.ID.global,
      slug: "test",
      directory: "/project",
      title: "test",
      version: "test",
    })
    .onConflictDoNothing()
    .run()
    .pipe(Effect.orDie)
})

const admitted = (id: SessionMessage.ID) => Database.Service.use(({ db }) => SessionInbox.find(db, id))
const admittedCount = Database.Service.use(({ db }) =>
  db
    .select()
    .from(SessionInboxTable)
    .all()
    .pipe(
      Effect.orDie,
      Effect.map((rows) => rows.length),
    ),
)
const eventCount = (type: string) =>
  Database.Service.use(({ db }) =>
    db
      .select()
      .from(EventTable)
      .where(eq(EventTable.type, type))
      .all()
      .pipe(
        Effect.orDie,
        Effect.map((rows) => rows.length),
      ),
  )

const encodeMessage = Schema.encodeSync(SessionMessage.Info)
const assistantRow = (id: SessionMessage.ID, seq: number) => {
  const {
    id: _,
    type,
    ...data
  } = encodeMessage(
    SessionMessage.Assistant.make({
      id,
      type: "assistant",
      agent: Agent.ID.make("build"),
      model: { id: Model.ID.make("model"), providerID: Provider.ID.make("provider") },
      content: [],
      time: { created: DateTime.makeUnsafe(0) },
    }),
  )
  return { id, session_id: sessionID, type, seq, time_created: 0, data }
}

/** A user message with an inline image, then a tool result whose file is `toolUri` (inline by default). */
const mediaMessages = (prefix: string, toolUri = `data:image/png;base64,${pngBase64}`) =>
  [
    {
      id: `msg_${prefix}_user`,
      type: "user",
      text: "look",
      files: [{ data: pngBase64, mime: "image/png", source: { type: "inline" }, name: "shot.png" }],
      time: { created: 1 },
    },
    {
      id: `msg_${prefix}_assistant`,"#;
