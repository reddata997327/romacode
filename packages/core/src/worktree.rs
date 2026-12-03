//! Rust counterpart of the TypeScript module `romacode/packages/core/src/worktree.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Context, Effect, Layer, Schema } from "effect"
//   import { and, asc, desc, eq, isNull, sql } from "drizzle-orm"
//   import path from "path"
//   import { AbsolutePath } from "./schema.js"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Git } from "./git.js"
//   import { Node } from "@romacode/util/effect/app-node"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Slug } from "./util/slug.js"
//   import { Bus } from "./bus.js"
//   import { Database } from "./database/database.js"
//   import { Location } from "./location.js"
//   import type { FileSystem } from "./filesystem.js"
//   import { LocationServiceMap } from "./location-service-map.js"
//   import { Project } from "./project.js"
//   import { Worktree } from "@romacode/schema/worktree"
//   import { WorktreeTable } from "./worktree/sql.js"
//   import { canonical, DirectoryUnavailableError } from "./worktree/directory.js"
//   import type { EffectDrizzleSqlite } from "./database/drizzle.js"
//   import { ProjectTable } from "./project/sql.js"
//   import { AppProcess } from "@romacode/util/process"
//   import { ChildProcess } from "effect/process"
//   import { EnvironmentHost } from "./environment/host.js"
//   import { WorktreeStrategies } from "./worktree/strategies.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const StrategyID_SOURCE: &str = r#"Worktree.StrategyID"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type StrategyID = String /* typeof StrategyID.Type */; // original: type StrategyID = typeof StrategyID.Type
pub const CreateInput_SOURCE: &str = r#"Worktree.CreateInput"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CreateInput = String /* typeof CreateInput.Type */; // original: type CreateInput = typeof CreateInput.Type
pub const RemoveInput_SOURCE: &str = r#"Worktree.RemoveInput"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type RemoveInput = String /* typeof RemoveInput.Type */; // original: type RemoveInput = typeof RemoveInput.Type
pub const Info_SOURCE: &str = r#"Worktree.Info"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Info = String /* typeof Info.Type */; // original: type Info = typeof Info.Type
pub const List_SOURCE: &str = r#"Worktree.List"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type List = String /* typeof List.Type */; // original: type List = typeof List.Type
pub const ListEntry_SOURCE: &str = r#"Worktree.ListEntry"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ListEntry = String /* typeof ListEntry.Type */; // original: type ListEntry = typeof ListEntry.Type
#[derive(Debug, Clone, Default)]
pub struct SourceDirectoryNotFoundError {
}

impl SourceDirectoryNotFoundError {
}
#[derive(Debug, Clone, Default)]
pub struct DestinationExistsError {
}

impl DestinationExistsError {
}
#[derive(Debug, Clone, Default)]
pub struct InvalidDirectoryError {
}

impl InvalidDirectoryError {
}
#[derive(Debug, Clone, Default)]
pub struct StrategyUnavailableError {
}

impl StrategyUnavailableError {
}
pub type Error = String /* | FileSystem.DirectoryNotFoundError
  | Project.NotFoundError
  | SourceDirectoryNotFoundError
  | DestinationExistsError
  | DirectoryUnavailableError
  | InvalidDirectoryError
  | StrategyUnavailableError
  | Worktree.OperationError
  | AppProcess.AppProcessError
  | Git.WorktreeError */; // original: type Error = | FileSystem.DirectoryNotFoundError
  | Project.NotFoundError
  | SourceDirectoryNotFoundError
  | DestinationExistsError
  | DirectoryUnavailableError
  | InvalidDirectoryError
  | StrategyUnavailableError
  | Worktree.OperationError
  | AppProcess.AppProcessError
  | Git.WorktreeError
pub const Event_SOURCE: &str = r#"Worktree.Event"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub list: String /* (input: { projectID: Project.ID }) => Effect.Effect<List, Project.NotFoundError> */,
    pub create: String /* (input: CreateInput, current?: WorktreeStrategies.Interface) => Effect.Effect<Info, Error> */,
    pub remove: String /* (input: RemoveInput, current?: WorktreeStrategies.Interface) => Effect.Effect<void, Error> */,
    pub refresh: String /* ( */,
    pub input: String /* { projectID: Project.ID }, */,
    pub current: Option<String /* WorktreeStrategies.Interface, */>,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const node_SOURCE: &str = r#"Node.makeGlobalNode({
  service: Service,
  layer,
  deps: [FSUtil.node, Bus.node, Database.node, AppProcess.node, EnvironmentHost.node, LocationServiceMap.node],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type { Strategy, Editor } from "./worktree/strategies.js"




,
) {}

,
) {}

,
) {}

,
) {}

interface StoredInput {
  readonly directory: AbsolutePath
  readonly strategy?: StrategyID
  readonly replace?: boolean
}

type DatabaseClient = EffectDrizzleSqlite.EffectSQLiteDatabase
type Transaction = Parameters<Parameters<DatabaseClient["transaction"]>[0]>[0]





const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const fs = yield* FSUtil.Service
    const database = yield* Database.Service
    const db = database.db
    const bus = yield* Bus.Service
    const processService = yield* AppProcess.Service
    const host = yield* EnvironmentHost.Service
    const local = host.available
    const locations = yield* LocationServiceMap.Service
    const unavailable = () => new Worktree.OperationError({ message: "Worktrees require a local environment" })
    const project = Effect.fnUntraced(function* (projectID: Project.ID) {
      const row = yield* db.select().from(ProjectTable).where(eq(ProjectTable.id, projectID)).get().pipe(Effect.orDie)
      if (!row) return yield* new Project.NotFoundError({ projectID })
      return row
    })

    const load = Effect.fnUntraced(function* (directory: AbsolutePath, current?: WorktreeStrategies.Interface) {
      if (!local) return yield* unavailable()
      if (!(yield* fs.isDir(directory))) return yield* new DirectoryUnavailableError({ directory })
      if (current?.directory === directory) return current.get()
      const { Plugin } = yield* Effect.promise(() => import("./plugin.js"))
      const context = yield* locations.contextEffect(Location.Ref.make({ directory }))
      yield* Context.get(context, Plugin.Service).awaitActivation
      return Context.get(context, WorktreeStrategies.Service).get()
    })

    const changed = Effect.fnUntraced(function* (projectID: Project.ID, update: boolean) {
      if (update) yield* bus.publish(Event.Updated, { projectID })
    })

    const ops = {
      list: Effect.fnUntraced(function* (projectID: Project.ID) {
        const rows = yield* db
          .select({ directory: WorktreeTable.directory, strategy: WorktreeTable.strategy })
          .from(WorktreeTable)
          .where(eq(WorktreeTable.project_id, projectID))
          .orderBy(desc(WorktreeTable.time_created), asc(WorktreeTable.directory))
          .all()
          .pipe(Effect.orDie)
        return rows.map((row) => ({ directory: row.directory, strategy: row.strategy ?? undefined }))
      }),
      find: Effect.fnUntraced(function* (projectID: Project.ID, directory: AbsolutePath) {
        const row = yield* db
          .select({ directory: WorktreeTable.directory, strategy: WorktreeTable.strategy })
          .from(WorktreeTable)
          .where(and(eq(WorktreeTable.project_id, projectID), eq(WorktreeTable.directory, directory)))
          .get()
          .pipe(Effect.orDie)
        return row ? { directory: row.directory, strategy: row.strategy ?? undefined } : undefined
      }),
      create: (projectID: Project.ID, input: StoredInput, tx?: Transaction) =>
        (tx ?? db)
          .insert(WorktreeTable)
          .values({
            project_id: projectID,
            directory: input.directory,
            strategy: input.strategy,
          })
          .onConflictDoUpdate({
            target: [WorktreeTable.project_id, WorktreeTable.directory],
            set: {
              strategy: input.strategy ?? null,
            },
            // Discovery may claim an unowned row, but never replace another strategy's ownership.
            setWhere: input.replace ? undefined : input.strategy ? isNull(WorktreeTable.strategy) : sql`false`,
          })
          .returning({ directory: WorktreeTable.directory })
          .get()
          .pipe(
            Effect.orDie,
            Effect.map((row) => row !== undefined),
          ),
      remove: (projectID: Project.ID, directory: AbsolutePath, tx?: Transaction) =>
        (tx ?? db)
          .delete(WorktreeTable)
          .where(and(eq(WorktreeTable.project_id, projectID), eq(WorktreeTable.directory, directory)))
          .returning({ directory: WorktreeTable.directory })
          .get()
          .pipe(
            Effect.orDie,
            Effect.map((row) => row !== undefined),
          ),
    }

    const source = Effect.fnUntraced(function* (projectID: Project.ID, sourceDirectory: AbsolutePath) {
      const resolved = yield* canonical(fs, sourceDirectory)
      if ((yield* ops.find(projectID, resolved)) === undefined)
        return yield* new SourceDirectoryNotFoundError({ projectID, directory: resolved })
      return resolved
    })

    const getStrategy = Effect.fnUntraced(function* (
      id: StrategyID,
      strategies: ReadonlyMap<StrategyID, WorktreeStrategies.Strategy>,
    ) {
      const found = strategies.get(id)
      if (!found) return yield* new StrategyUnavailableError({ strategy: id })
      return found
    })

    const create = Effect.fn("Worktree.create")(function* (input: CreateInput, current?: WorktreeStrategies.Interface) {
      const row = yield* project(input.projectID)
      const settings = yield* load(row.worktree, current)
      const selected = yield* getStrategy(settings.selected, settings.strategies)
      const directory = input.directory ?? settings.directory
      const sourceDirectory = yield* source(input.projectID, input.from ?? row.worktree)
      yield* fs.makeDirectory(directory, { recursive: true }).pipe(Effect.orDie)
      const name = input.name ?? Slug.create()
      let suffix = 1
      let worktreeDirectory = AbsolutePath.make(path.join(directory, name))
      while (yield* fs.existsSafe(worktreeDirectory)) {
        suffix++
        if (suffix > 10) return yield* new DestinationExistsError({ directory: worktreeDirectory })
        worktreeDirectory = AbsolutePath.make(path.join(directory, `${name}-${suffix}`))
      }

      const created = yield* selected
        .create({
          directory"#;
