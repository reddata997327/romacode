//! Rust counterpart of the TypeScript module `romacode/packages/core/test/location-activity.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { FileSystem } from "@romacode/core/filesystem"
//   import { describe, expect } from "bun:test"
//   import { Clock, Context, Deferred, Duration, Effect, Fiber, Layer, Schema } from "effect"
//   import { TestClock } from "effect/testing"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { Bus } from "@romacode/core/bus"
//   import { Config } from "@romacode/core/config"
//   import { Database } from "@romacode/core/database/database"
//   import { Form } from "@romacode/core/form"
//   import { Job } from "@romacode/core/job"
//   import { Location } from "@romacode/core/location"
//   import { LocationActivity } from "@romacode/core/location-activity"
//   import { LocationServiceMap, type LocationServices } from "@romacode/core/location-services"
//   import { Project } from "@romacode/core/project"
//   import { ProjectTable } from "@romacode/core/project/sql"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Session } from "@romacode/core/session"
//   import { SessionExecution } from "@romacode/core/session/execution"
//   import { SessionEvent } from "@romacode/core/session/event"
//   import { SessionRunner } from "@romacode/core/session/runner/index"
//   import { SessionTable } from "@romacode/core/session/sql"
//   import { SessionStore } from "@romacode/core/session/store"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Per-workspace experimental.location_idle_timeout, read by each location's Config.
const idleTimeouts = new Map<string, Duration.Duration | false>()

// Keep real execution ownership, location caching, forms, and eviction. The fixture
// runner waits on a form instead of making a model request before asking a question.
const locations = Layer.effect(
  LocationServiceMap.Service,
  Effect.gen(function* () {
    const bus = yield* Bus.Service
    const map = yield* makeLocationServiceMap(
      (ref: Location.Ref) =>
        // The fixture only exercises these four Location services.
        // oxlint-disable-next-line typescript-eslint/no-unsafe-type-assertion
        Layer.mergeAll(
          Config.testLayer(
            idleTimeouts.has(ref.workspaceID ?? "")
              ? [
                  new Document({
                    type: "document",
                    info: new Info({
                      experimental: new ConfigExperimental.Info({
                        location_idle_timeout: idleTimeouts.get(ref.workspaceID ?? ""),
                      }),
                    }),
                  }),
                ]
              : [],
          ),
          Layer.succeed(
            Location.Service,
            Location.Service.of({
              directory: ref.directory,
              workspaceID: ref.workspaceID,
              project: { id: Project.ID.global, directory: ref.directory, canonical: ref.directory },
            }),
          ),
          Layer.effect(
            SessionRunner.Service,
            Effect.gen(function* () {
              const forms = yield* Form.Service
              return SessionRunner.Service.of({
                drain: ({ sessionID }) =>
                  forms
                    .ask({
                      sessionID,
                      title: "Questions",
                      fields: [{ key: "runtime", type: "string" }],
                    })
                    .pipe(
                      Effect.orDie,
                      Effect.as(SessionRunner.DrainResult.Complete()),
                      Effect.onInterrupt(() => Effect.sleep("5 minutes")),
                    ),
              })
            }),
          ),
        ).pipe(
          Layer.provideMerge(Form.layer),
          Layer.provide(Layer.succeed(Bus.Service, bus)),
          Layer.fresh,
        ) as unknown as Layer.Layer<LocationServices, FileSystem.DirectoryNotFoundError>,
      { idleTimeToLive: Duration.infinity },
    )
    return map
  }),
)

const it = testEffect(
  AppNodeBuilder.build(
    LayerNode.group([
      Database.node,
      Bus.node,
      Job.node,
      SessionStore.node,
      LocationServiceMap.node,
      SessionExecution.node,
      LocationActivity.node,
    ]),
    [
      LocationServiceMap.node.replace(
        makeGlobalNode({
          service: LocationServiceMap.Service,
          layer: locations,
          deps: [Bus.node],
        }),
      ),
    ],
  ),
)

describe("LocationActivity eviction", () => {
  for (const count of [1, 2]) {
    it.effect(`keeps a location with ${count} executions waiting on a question until they go idle`, () =>
      Effect.gen(function* () {
        const db = (yield* Database.Service).db
        const bus = yield* Bus.Service
        const map = yield* LocationServiceMap.Service
        const execution = yield* SessionExecution.Service
        const store = yield* SessionStore.Service
        const sessionIDs = Array.from({ length: count }, (_, index) => Session.ID.make(`ses_waiting_question_${index}`))
        const ref = LocationServiceMap.canonical({ directory: AbsolutePath.make("/project") })
        const idle = Location.Ref.make({ directory: ref.directory, workspaceID: Workspace.ID.make("wrk_idle") })
        yield* db
          .insert(ProjectTable)
          .values({ id: Project.ID.global, worktree: ref.directory, sandboxes: [] })
          .run()
          .pipe(Effect.orDie)
        yield* db
          .insert(SessionTable)
          .values(
            sessionIDs.map((sessionID) => ({
              id: sessionID,
              project_id: Project.ID.global,
              slug: "question",
              directory: ref.directory,
              title: "Waiting question",
              version: "test",
            })),
          )
          .run()
          .pipe(Effect.orDie)

        const created = yield* Deferred.make<void>()
        const pending: Form.Info[] = []
        const interrupted: SessionEvent.Execution.Interrupted["data"][] = []
        const unsubscribe = yield* bus.listen((event) =>
          Effect.gen(function* () {
            if (event.type === SessionEvent.Execution.Interrupted.type) {
              interrupted.push(Schema.decodeUnknownSync(SessionEvent.Execution.Interrupted.data)(event.data))
            }
            if (event.type !== Form.Event.Created.type) return
            pending.push(Schema.decodeUnknownSync(Form.Event.Created.data)(event.data).form)
            if (pending.length === count) yield* Deferred.succeed(created, undefined)
          }),
        )
        yield* Effect.addFinalizer(() => unsubscribe)
        const running = yield* Effect.forEach(sessionIDs, (sessionID) =>
          execution.resume(sessionID).pipe(Effect.exit, Effect.forkScoped),
        )
        yield* Deferred.await(created)
        const context = yield* map.contextEffect(ref).pipe(Effect.scoped)
        const forms = Context.get(context, Form.Service)
        yield* Location.Service.pipe(Effect.provide(map.get(idle)), Effect.scoped)

        // Human input produces no durable activity while the question is pending.
        yield* TestClock.adjust("1 minute")
        yield* TestClock.adjust("62 minutes")
        // The idle sibling expired in the same sweep; the waiting executions keep theirs.
        expect(yield* map.keys).toEqual([ref])
        expect(Array.from(yield* execution.active).toSorted()).toEqual(sessionIDs.toSorted())
        expect(interrupted).toEqual([])
       "#;
