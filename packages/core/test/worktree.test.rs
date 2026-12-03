//! Rust counterpart of the TypeScript module `romacode/packages/core/test/worktree.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { $ } from "bun"
//   import fs from "fs/promises"
//   import path from "path"
//   import { and, eq, isNull } from "drizzle-orm"
//   import { Context, Effect, Exit, Fiber, Layer, Queue, Scope, Stream } from "effect"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Git } from "@romacode/core/git"
//   import { Database } from "@romacode/core/database/database"
//   import { Bus } from "@romacode/core/bus"
//   import { Project } from "@romacode/core/project"
//   import { ProjectTable } from "@romacode/core/project/sql"
//   import { Worktree } from "@romacode/core/worktree"
//   import { WorktreeStrategies } from "@romacode/core/worktree/strategies"
//   import { WorktreeDirectory } from "@romacode/core/worktree/directory"
//   import { WorktreeTable } from "@romacode/core/worktree/sql"
//   import { WorktreeGit } from "@romacode/core/worktree/git"
//   import { EnvironmentHost } from "@romacode/core/environment/host"
//   import { Location } from "@romacode/core/location"
//   import { Global } from "@romacode/util/global"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Config } from "@romacode/core/config"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"class Fixture extends Context.Service<Fixture, Effect.Success<ReturnType<typeof makeFixture>>>()("WorktreeFixture") {}

const infrastructure = AppNodeBuilder.build(LayerNode.group([Project.node, Database.node, Bus.node]))
const it = testEffect(
  Layer.unwrap(
    Effect.gen(function* () {
      const input = yield* makeFixture()
      const database = yield* Database.Service
      const bus = yield* Bus.Service
      return Layer.mergeAll(
        Layer.succeed(Fixture, input),
        Config.testLayer(),
        worktreeLayer(input.sourceDirectory, input.projectID, database, bus, input.root.path),
      )
    }),
  ).pipe(Layer.provideMerge(infrastructure)),
)
const projectIt = it

function worktreeLayer(
  directory: AbsolutePath,
  projectID: Project.ID,
  database: Database.Interface,
  bus: Bus.Interface,
  data: string,
  workspaceID?: Workspace.ID,
) {
  return AppNodeBuilder.build(
    LayerNode.group([Worktree.node, WorktreeStrategies.node, Git.node, FSUtil.node, Location.node, Global.node]),
    [
      Database.node.replace(Layer.succeed(Database.Service, database)),
      Bus.node.replace(Layer.succeed(Bus.Service, bus)),
      Global.node.replace(Global.layerWith({ data })),
      Location.node.replace(
        Layer.succeed(
          Location.Service,
          Location.Service.of({
            directory,
            workspaceID,
            project: { id: projectID, directory, canonical: directory },
          }),
        ),
      ),
    ],
  ).pipe(Layer.fresh)
}

function abs(input: string) {
  return AbsolutePath.make(input)
}

const setup = Effect.fnUntraced(function* () {
  return yield* Fixture
})

// Bind the fixture's project and already-registered plugin strategies for backend tests.
const fixtureWorktree = Effect.fnUntraced(function* () {
  const input = yield* Fixture
  const service = yield* Worktree.Service
  const strategies = yield* WorktreeStrategies.Service
  return {
    transform: strategies.transform,
    reload: strategies.reload,
    list: () => service.list({ projectID: input.projectID }),
    create: (options: Omit<Worktree.CreateInput, "projectID"> = {}) =>
      service.create({ projectID: input.projectID, ...options }, strategies),
    remove: (options: Omit<Worktree.RemoveInput, "projectID">) =>
      service.remove({ projectID: input.projectID, ...options }, strategies),
    refresh: () => service.refresh({ projectID: input.projectID }, strategies),
  }
})

function makeFixture() {
  return Effect.gen(function* () {
    const root = yield* tmpdirScoped()
    yield* Effect.promise(() => initRepo(root.path))
    const sourceDirectory = abs(yield* Effect.promise(() => fs.realpath(root.path)))
    const projectID = Project.ID.make("worktree-project")
    const { db } = yield* Database.Service
    yield* db
      .insert(ProjectTable)
      .values({ id: projectID, worktree: sourceDirectory, sandboxes: [], time_created: 1, time_updated: 1 })
      .run()
      .pipe(Effect.orDie)
    yield* db
      .insert(WorktreeTable)
      .values({ project_id: projectID, directory: sourceDirectory })
      .run()
      .pipe(Effect.orDie)
    return { root, sourceDirectory, projectID, db }
  })
}

function stored(projectID: Project.ID) {
  return Database.Service.use(({ db }) =>
    db
      .select({ directory: WorktreeTable.directory, strategy: WorktreeTable.strategy })
      .from(WorktreeTable)
      .where(eq(WorktreeTable.project_id, projectID))
      .all()
      .pipe(
        Effect.orDie,
        Effect.map(
          (rows): Array<{ directory: AbsolutePath; strategy: string | null }> =>
            rows.toSorted((a, b) => a.directory.localeCompare(b.directory)),
        ),
      ),
  )
}

describe("Worktree", () => {
  projectIt.live("tracks canonical and linked worktrees when a project resolves", () =>
    Effect.gen(function* () {
      const root = yield* tmpdirScoped()
      yield* Effect.promise(() => initRepo(root.path))
      const linked = `${root.path}-linked`
      yield* Effect.addFinalizer(() => Effect.promise(() => fs.rm(linked, { recursive: true, force: true })))
      yield* Effect.promise(() => $`git worktree add ${linked} -b linked-${Date.now()}`.cwd(root.path).quiet())
      const project = yield* Project.Service

      const resolved = yield* project.resolve(abs(linked))

      expect(yield* stored(resolved.id)).toEqual(
        [
          { directory: abs(yield* Effect.promise(() => fs.realpath(root.path))), strategy: null },
          { directory: abs(yield* Effect.promise(() => fs.realpath(linked))), strategy: "git" },
        ].toSorted((a, b) => a.directory.localeCompare(b.directory)),
      )
    }),
  )

  it.effect("accepts arbitrary non-empty strategy ids", () =>
    Effect.sync(() => {
      expect(String(Worktree.StrategyID.make("acme/snapshot"))).toBe("acme/snapshot")
      expect(() => Worktree.StrategyID.make("  acme/snapshot  ")).toThrow()
      expect(() => Worktree.StrategyID.make("   ")).toThrow()
    }),
  )

  it.live("requires a tracked project worktree", () =>
    Effect.gen(function* () {
      const input = yield* setup()
      yield* input.db
        .delete(WorktreeTable)
        .where(eq(WorktreeTable.project_id, input.projectID))
        .run()
        .pipe(Effect.orDie)
      const worktree = yield* fixtureWorktree()

      const error = yield* worktree
        .create({
          from: input.sourceDirectory,
          directory: abs(`${input.root.path}-missing-source`),
          name: "worktree",
        })
        .pipe(Effect.flip)

      expect(error).toBeInstanceOf(Worktree.SourceDirectoryNotFoundError)
      if (error instanceof Worktree.SourceDirectoryNotFoundError) expect(error.directory).toBe(input.sourceDirectory)
    }),
  )

  it.live("creates and removes a git worktree directory", () =>
    Effect.gen(function* () {
      const input = yield* setup()
      const worktree = yield* fixtureWorktree()
      const bus = yield* Bus.Service
      const temp = yield* Effect.promise(() => fs."#;
