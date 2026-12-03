//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/move.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Session } from "@romacode/schema/session"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Global } from "@romacode/util/global"
//   import { Cause, Context, Effect, Layer, Schema } from "effect"
//   import path from "path"
//   import { Bus } from "../bus.js"
//   import { Database } from "../database/database.js"
//   import { FileAccess } from "../file-access.js"
//   import { Instance } from "../instance/service.js"
//   import { Location } from "../location.js"
//   import { LocationServiceMap } from "../location-service-map.js"
//   import { Project } from "../project.js"
//   import { AbsolutePath, RelativePath } from "../schema.js"
//   import { NotFoundError } from "./error.js"
//   import { SessionEvent } from "./event.js"
//   import { SessionExecution } from "./execution.js"
//   import { SessionInbox } from "./inbox.js"
//   import { SessionMessage } from "./message.js"
//   import { SessionProjector } from "./projector.js"
//   import { SessionRunner } from "./runner/index.js"
//   import { SessionStore } from "./store.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct DestinationNotFoundError {
}

impl DestinationNotFoundError {
}
#[derive(Debug, Clone, Default)]
pub struct DestinationNotDirectoryError {
}

impl DestinationNotDirectoryError {
}
#[derive(Debug, Clone, Default)]
pub struct DestinationUnavailableError {
}

impl DestinationUnavailableError {
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub move: String /* (input: { */,
    pub sessionID: String /* Session.ID */,
    pub directory: AbsolutePath,
    pub workspaceID: Option<String /* Location.Ref["workspaceID"] */>,
    pub delivery: Option<String /* SessionInbox.Delivery */>,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const node_SOURCE: &str = r#"makeGlobalNode({
  service: Service,
  layer,
  deps: [
    FSUtil.node,
    Global.node,
    Project.node,
    LocationServiceMap.node,
    SessionStore.node,
    SessionExecution.node,
    Instance.node,
    SessionInbox.node,
    Database.node,
    Bus.node,
    SessionProjector.node,
  ],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#",
) {}

,
) {}

,
) {}





const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const fs = yield* FSUtil.Service
    const global = yield* Global.Service
    const projects = yield* Project.Service
    const locations = yield* LocationServiceMap.Service
    const store = yield* SessionStore.Service
    const execution = yield* SessionExecution.Service
    const instances = yield* Instance.Service
    const admission = yield* SessionInbox.Service
    const database = yield* Database.Service
    const bus = yield* Bus.Service

    const get = Effect.fn("SessionMove.get")(function* (sessionID: Session.ID) {
      const session = yield* store.get(sessionID)
      if (!session) return yield* new NotFoundError({ sessionID })
      return session
    })

    const resolveDestination = Effect.fn("SessionMove.resolveDestination")(function* (
      session: Session.Info,
      input: Parameters<Interface["move"]>[0],
    ) {
      // Resolved like a tool's path: `~`, `~/` and, on Windows, `~\` expand to the home directory.
      const directory = AbsolutePath.make(
        FileAccess.resolvePath(session.location.directory, input.directory.trim(), global.home),
      )
      const info = yield* fs.stat(directory).pipe(Effect.orElseSucceed(() => undefined))
      if (!info) return yield* new DestinationNotFoundError({ directory })
      if (info.type !== "Directory") return yield* new DestinationNotDirectoryError({ directory })
      const project = yield* projects.resolve(directory)
      const destination: SessionInbox.MovePayload = {
        location: Location.Ref.make({ directory, workspaceID: input.workspaceID }),
        projectID: project.id,
        subpath: RelativePath.make(path.relative(project.directory, directory).replaceAll("\\", "/")),
      }
      yield* locations.contextEffect(destination.location).pipe(
        Effect.scoped,
        Effect.catchCause((cause) => {
          if (Cause.hasInterruptsOnly(cause))
            return Effect.failCause(Cause.fromReasons<never>(cause.reasons.filter(Cause.isInterruptReason)))
          return Effect.logWarning("session move destination unavailable", { directory, cause }).pipe(
            Effect.andThen(Effect.fail(new DestinationUnavailableError({ directory }))),
          )
        }),
      )
      return destination
    })

    const sourceUnavailable = Effect.fn("SessionMove.sourceUnavailable")(function* (session: Session.Info) {
      if (yield* execution.isActive(session.id)) return false
      if (!(yield* fs.isDir(session.location.directory))) return true
      return yield* SessionRunner.Service.pipe(
        instances.provide(session),
        Effect.as(false),
        Effect.catchCause((cause) =>
          Cause.hasInterrupts(cause)
            ? Effect.failCause(Cause.fromReasons<never>(cause.reasons.filter(Cause.isInterruptReason)))
            : Effect.succeed(true),
        ),
      )
    })

    const service: Interface = Service.of({
      move: Effect.fn("SessionMove.move")(function* (input) {
        const session = yield* get(input.sessionID)
        const destination = yield* resolveDestination(session, input)
        // Probe outside the inbox lock so cancellation remains available during initialization.
        const unavailable = yield* sourceUnavailable(session)
        const item = SessionInbox.Item.make({
          type: "move",
          payload: destination,
          delivery: input.delivery ?? "steer",
        })
        yield* admission.serialized(
          input.sessionID,
          Effect.gen(function* () {
            const latest = yield* get(input.sessionID)
            // Only recover the placement we probed; active runners retain their step-boundary handoff.
            if (
              unavailable &&
              latest.location.directory === session.location.directory &&
              latest.location.workspaceID === session.location.workspaceID &&
              !(yield* execution.isActive(input.sessionID))
            ) {
              const cancellations = (yield* SessionInbox.moveIDs(database.db, input.sessionID)).map(
                (item) => [SessionEvent.InboxCancelled, { sessionID: input.sessionID, inboxID: item.id }] as const,
              )
              const moved = [SessionEvent.Moved, { sessionID: input.sessionID, ...destination }] as const
              const first = cancellations[0]
              if (!first) return yield* bus.publish(...moved).pipe(Effect.asVoid)
              return yield* bus.publishAll([first, ...cancellations.slice(1), moved])
            }
            yield* admission
              .admit({
                id: SessionMessage.ID.create(),
                sessionID: input.sessionID,
                item,
              })
              .pipe(Effect.orDie)
          }),
        )
        yield* execution.wake(input.sessionID)
        const children = yield* store.list({ directory: session.location.directory, parentID: session.id })
        yield* Effect.forEach(
          children.filter((child) => child.location.workspaceID === session.location.workspaceID),
          (child) =>
            service
              .move({
                sessionID: child.id,
                directory: destination.location.directory,
                workspaceID: input.workspaceID,
                delivery: input.delivery,
              })
              .pipe(
                Effect.catch((error) =>
                  Effect.logWarning("session move did not reach child", { sessionID: child.id, error }),
                ),
              ),
          { discard: true },
        )
      }),
    })
    return service
  }),
)"#;
