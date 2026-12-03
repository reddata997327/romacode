//! Rust counterpart of the TypeScript module `romacode/packages/core/test/session-create.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { $ } from "bun"
//   import fs from "fs/promises"
//   import path from "path"
//   import { DateTime, Effect, Layer, Stream } from "effect"
//   import { TestClock } from "effect/testing"
//   import { Money } from "@romacode/schema/money"
//   import { Shell } from "@romacode/schema/shell"
//   import { Skill } from "@romacode/schema/skill"
//   import { Agent } from "@romacode/core/agent"
//   import { and, asc, eq } from "drizzle-orm"
//   import { Database } from "@romacode/core/database/database"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Hash } from "@romacode/util/hash"
//   import { Bus } from "@romacode/core/bus"
//   import { EventTable } from "@romacode/core/event/sql"
//   import { Instructions } from "@romacode/core/instructions/index"
//   import { Location } from "@romacode/core/location"
//   import { Model } from "@romacode/core/model"
//   import { Project } from "@romacode/core/project"
//   import { ProjectTable } from "@romacode/core/project/sql"
//   import { Provider } from "@romacode/core/provider"
//   import { AbsolutePath, RelativePath } from "@romacode/core/schema"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(
  AppNodeBuilder.build(
    LayerNode.group([
      Database.node,
      Bus.node,
      SessionProjector.node,
      SessionStore.node,
      SessionInbox.node,
      Session.node,
      SessionTransfer.node,
      InstructionEntry.node,
    ]),
    [
      Bus.node.replace(Bus.configured({ persist: true })),
      Project.node.replace(globalProjectNode),
      LocationServiceMap.node.replace(promptLocationNode),
      SessionExecution.node.replace(SessionExecution.noopLayer),
    ],
  ),
)
// Durable Object SQLite, which rejects statements that bind more than 100 parameters.
const durableIt = testEffect(
  AppNodeBuilder.build(
    LayerNode.group([
      Database.node,
      Bus.node,
      SessionProjector.node,
      SessionStore.node,
      SessionInbox.node,
      Session.node,
      SessionTransfer.node,
      InstructionEntry.node,
    ]),
    [
      Bus.node.replace(Bus.configured({ persist: true })),
      Project.node.replace(globalProjectNode),
      LocationServiceMap.node.replace(promptLocationNode),
      SessionExecution.node.replace(SessionExecution.noopLayer),
      Database.node.replace(
        Database.configuredClient(Layer.suspend(() => sqliteLayer({ storage: makeDurableObjectStorage() }))),
      ),
    ],
  ),
)
const liveIt = testEffect(
  AppNodeBuilder.build(
    LayerNode.group([
      Database.node,
      Bus.node,
      Project.node,
      SessionProjector.node,
      SessionStore.node,
      SessionInbox.node,
      Session.node,
    ]),
    [
      Bus.node.replace(Bus.configured({ persist: true })),
      SessionExecution.node.replace(SessionExecution.noopLayer),
      offlineModels,
    ],
  ),
)
const projectIt = testEffect(
  AppNodeBuilder.build(
    LayerNode.group([
      Database.node,
      Bus.node,
      Project.node,
      SessionProjector.node,
      SessionStore.node,
      SessionInbox.node,
      Session.node,
    ]),
    [
      Bus.node.replace(Bus.configured({ persist: true })),
      // Project adoption needs plain-prompt admission, not live plugin/provider startup.
      LocationServiceMap.node.replace(promptLocationNode),
      SessionExecution.node.replace(SessionExecution.noopLayer),
    ],
  ),
)
const location = Location.Ref.make({ directory: AbsolutePath.make("/project") })
const id = Session.ID.create()

/** Public session events from a `log` read, without synced markers. */
const logEvents = (session: Session.Interface, sessionID: Session.ID, follow?: boolean) =>
  session
    .log({ sessionID, follow })
    .pipe(Stream.filter((item): item is SessionEvent.DurableEvent => !Bus.isSynced(item)))

/** Records one completed step, the way the runner does, so the Session's history shows which agent ran. */
const completeStep = Effect.fn(function* (sessionID: Session.ID, agent: Agent.ID) {
  const bus = yield* Bus.Service
  const assistantMessageID = SessionMessage.ID.create()
  yield* bus.publish(SessionEvent.Step.Started, {
    sessionID,
    assistantMessageID,
    agent,
    model: Model.Ref.make({ id: Model.ID.make("model"), providerID: Provider.ID.make("provider") }),
    started: 0,
  })
  yield* bus.publish(SessionEvent.Step.Ended, {
    sessionID,
    assistantMessageID,
    finish: "stop",
    cost: Money.USD.zero,
    tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
  })
})

const assertCreateInputTypes = (session: Session.Interface) => {
  // @ts-expect-error location or parentID is required.
  session.create({})
  // @ts-expect-error child sessions inherit their parent's location.
  session.create({ parentID: Session.ID.create(), location })
}
void assertCreateInputTypes

function withTmp<A, E, R>(f: (directory: string) => Effect.Effect<A, E, R>) {
  return tmpdirScoped().pipe(Effect.flatMap((tmp) => f(tmp.path)))
}

describe("Session.create", () => {
  liveIt.live("preserves the project canonical directory when creating a session in another clone", () =>
    withTmp((directory) =>
      Effect.gen(function* () {
        const main = AbsolutePath.make(path.join(directory, "repo"))
        const clone = AbsolutePath.make(path.join(directory, "other-clone"))
        yield* Effect.promise(async () => {
          await $`git init -q ${main}`.cwd(directory)
          await $`git -c user.name=Test -c user.email=test@romacode.test -c commit.gpgsign=false commit --allow-empty -qm root`
            .cwd(main)
            .quiet()
          await $`git remote add origin git@github.com:owner/repo.git`.cwd(main)
          await $`git clone --no-hardlinks ${main} ${clone}`.quiet()
          await $`git remote set-url origin https://github.com/owner/repo.git`.cwd(clone)
        })
        const sessions = yield* Session.Service
        const projects = yield* Project.Service
        const first = yield* sessions.create({ location: Location.Ref.make({ directory: main }) })
        const second = yield* sessions.create({ location: Location.Ref.make({ directory: clone }) })

        expect(second.projectID).toBe(first.projectID)
        expect((yield* projects.list()).find((project) => project.id === first.projectID)?.canonical).toBe(main)
        expect((yield* sessions.get(first.id)).location.directory).toBe(main)
        expect((yield* sessions.get(second.id)).location.directory).toBe(clone)
      }),
    ),
  )

  testEffect(Layer.empty).live("repeat Session.create on the same location spawns no git", () =>
    withTmp((directory) =>
      Effect.gen(function* () {
        yield* Effect.promise(() => initGit(directory))
        const counter = countingSpawner()
        const layer = AppNodeBuilder.build(
          LayerNode.group([
            Database.node,
            Bus.node,
            Project.node,
            LocationServiceMap.node,
            SessionProjector.node,
            SessionStore.node,
            Session.node,
          ]),
          [
            Bus.node.replace(Bus.configured({ persist: true })),
            SessionExecution.node.replace(SessionExecution.no"#;
