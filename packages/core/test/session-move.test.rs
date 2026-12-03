//! Rust counterpart of the TypeScript module `romacode/packages/core/test/session-move.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { FileSystem } from "@romacode/core/filesystem"
//   import { describe, expect } from "bun:test"
//   import path from "path"
//   import { chmod, mkdir, readdir, rm } from "fs/promises"
//   import { Cause, Context, Deferred, Duration, Effect, Exit, Fiber, Layer, LayerMap, Queue } from "effect"
//   import { Worktree } from "@romacode/schema/worktree"
//   import { Workspace } from "@romacode/schema/workspace"
//   import { Bus } from "@romacode/core/bus"
//   import { Config } from "@romacode/core/config"
//   import { Database } from "@romacode/core/database/database"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Instance } from "@romacode/core/instance"
//   import { Location } from "@romacode/core/location"
//   import { LocationServiceMap } from "@romacode/core/location-service-map"
//   import { makeLocationServiceMap } from "./fixture/location-service-map"
//   import type { LocationServices } from "@romacode/core/location-services"
//   import { Project } from "@romacode/core/project"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Session } from "@romacode/core/session"
//   import { SessionEvent } from "@romacode/core/session/event"
//   import { SessionExecution } from "@romacode/core/session/execution"
//   import { SessionMove } from "@romacode/core/session/move"
//   import { SessionProjector } from "@romacode/core/session/projector"
//   import { SessionRunner } from "@romacode/core/session/runner/index"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(
  AppNodeBuilder.build(
    LayerNode.group([Database.node, Bus.node, SessionProjector.node, SessionStore.node, Session.node]),
    [Project.node.replace(globalProjectNode), SessionExecution.node.replace(SessionExecution.noopLayer), offlineModels],
  ),
)
const itWithActiveExecution = testEffect(
  AppNodeBuilder.build(
    LayerNode.group([
      Database.node,
      Bus.node,
      SessionProjector.node,
      SessionStore.node,
      SessionExecution.node,
      Session.node,
    ]),
    [
      Project.node.replace(globalProjectNode),
      LocationServiceMap.node.replace(
        Layer.effect(
          LocationServiceMap.Service,
          makeLocationServiceMap(
            (ref: Location.Ref) =>
              Layer.merge(
                LayerNode.compile(Location.boundNode(ref), {
                  replacements: [Project.node.replace(globalProjectNode), offlineModels],
                }),
                Layer.succeed(SessionRunner.Service, { drain: () => Effect.never }),
              ) as unknown as Layer.Layer<LocationServices, FileSystem.DirectoryNotFoundError>,
          ),
        ),
      ),
    ],
  ),
)
const unavailableLocations = Layer.effect(
  LocationServiceMap.Service,
  makeLocationServiceMap(
    () =>
      Layer.effectDiscard(Effect.die(new Error("broken location"))) as unknown as Layer.Layer<
        LocationServices,
        FileSystem.DirectoryNotFoundError
      >,
  ),
)
const itWithUnavailableDestination = testEffect(
  AppNodeBuilder.build(
    LayerNode.group([Database.node, Bus.node, SessionProjector.node, SessionStore.node, Session.node]),
    [
      Project.node.replace(globalProjectNode),
      SessionExecution.node.replace(SessionExecution.noopLayer),
      LocationServiceMap.node.replace(unavailableLocations),
    ],
  ),
)
const itWithExecution = testEffect(
  AppNodeBuilder.build(LayerNode.group([Session.node, SessionExecution.node]), [
    Global.node.replace(tempGlobalLayer),
    offlineModels,
  ]),
)
// Windows does not enforce POSIX mode bits, and root can traverse mode-000 directories.
const itWithPermissions =
  process.platform === "win32" || process.getuid?.() === 0 ? itWithExecution.live.skip : itWithExecution.live
const itWithInstance = testEffect(Layer.empty)
const sourceProbe = (options: { execution?: boolean } = {}) =>
  Effect.gen(function* () {
    const tmp = yield* tmpdirScoped()
    const source = AbsolutePath.make(path.join(tmp.path, "source"))
    const destination = AbsolutePath.make(tmp.path)
    yield* Effect.promise(() => mkdir(source))
    const probes = yield* Queue.unbounded<Deferred.Deferred<void>>()
    const context = yield* Layer.build(
      AppNodeBuilder.build(LayerNode.group([Session.node, Bus.node, SessionExecution.node]), [
        Global.node.replace(tempGlobalLayer),
        ...(options.execution ? [] : [SessionExecution.node.replace(SessionExecution.noopLayer)]),
        offlineModels,
        Instance.node.replace(
          makeGlobalNode({
            service: Instance.Service,
            deps: [LocationServiceMap.node],
            layer: Layer.effect(
              Instance.Service,
              Effect.gen(function* () {
                const locations = yield* LocationServiceMap.Service
                return Instance.Service.of({
                  provide: (session) => (effect) =>
                    Effect.gen(function* () {
                      if (session.location.directory === source) {
                        const release = yield* Deferred.make<void>()
                        yield* Queue.offer(probes, release)
                        yield* Deferred.await(release)
                      }
                      return yield* effect.pipe(Effect.provide(locations.get(session.location)))
                    }),
                })
              }),
            ),
          }),
        ),
      ]),
    )
    return {
      source,
      destination,
      probes,
      session: Context.get(context, Session.Service),
      bus: Context.get(context, Bus.Service),
      execution: Context.get(context, SessionExecution.Service),
    }
  })

describe("Session.move", () => {
  itWithInstance.live("moves through the bound service without depending on the Session facade", () =>
    Effect.gen(function* () {
      const tmp = yield* tmpdirScoped()
      const directory = AbsolutePath.make(tmp.path)
      const context = yield* Layer.build(
        AppNodeBuilder.build(LayerNode.group([SessionMove.node, SessionStore.node, Bus.node, Project.node]), [
          Global.node.replace(tempGlobalLayer),
          Project.node.replace(globalProjectNode),
          SessionExecution.node.replace(SessionExecution.noopLayer),
          offlineModels,
        ]),
      )
      const moves = Context.get(context, SessionMove.Service)
      const store = Context.get(context, SessionStore.Service)
      const bus = Context.get(context, Bus.Service)
      const projects = Context.get(context, Project.Service)
      const sessionID = Session.ID.create()

      // Call outside the construction context: the service owns all of its dependencies.
      expect(yield* moves.move({ sessionID, directory }).pipe(Effect.flip)).toEqual(
        new Session.NotFoundError({ sessionID }),
      )
      yield* projects.resolve(directory)
      yield* bus.publish(SessionEvent.Created, {
        sessionID,
        slug: "move-service",
        version: "test",
        projectID: Project.ID.global,
        location: Location.Ref.make({ directory: AbsolutePath.make(path.join(tmp.path, "missing")) }),
      })
      yield* moves.move({ sessionID, directory })
      expect(yield* store.get(sessionID)).toMatchObject({
        location: { directory },
        projectID: Project.ID.global,
      })
    }),
  )

  itWithInstance.live("delegates to the provided move service", () =>
    Effect.gen(function* () {
      const tmp = yield* tmpdirScoped()
      const directory = AbsolutePath.make(tmp.path)
      const rejection ="#;
