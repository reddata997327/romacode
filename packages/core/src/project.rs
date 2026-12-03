//! Rust counterpart of the TypeScript module `romacode/packages/core/src/project.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Cache, Context, Duration, Effect, Layer, Schedule, Schema, Scope } from "effect"
//   import { ChildProcess } from "effect/process"
//   import { and, asc, desc, eq, gte, isNotNull, isNull, lt, lte, ne, sql } from "drizzle-orm"
//   import path, { type PlatformPath } from "path"
//   import { AbsolutePath } from "./schema.js"
//   import { Bus } from "./bus.js"
//   import { Database } from "./database/database.js"
//   import { EnvironmentHost } from "./environment/host.js"
//   import { Worktree } from "@romacode/schema/worktree"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Git } from "./git.js"
//   import { AppProcess } from "@romacode/util/process"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { Hash } from "@romacode/util/hash"
//   import { ProjectSchema } from "./project/schema.js"
//   import { ProjectTable, upsertProject } from "./project/sql.js"
//   import { ProjectIcon } from "./project/icon.js"
//   import { WorktreeTable } from "./worktree/sql.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ID_SOURCE: &str = r#"ProjectSchema.ID"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ID = String /* ProjectSchema.ID */; // original: type ID = ProjectSchema.ID
pub const Vcs_SOURCE: &str = r#"ProjectSchema.Vcs"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Vcs = String /* ProjectSchema.Vcs */; // original: type Vcs = ProjectSchema.Vcs
pub const Current_SOURCE: &str = r#"ProjectSchema.Current"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Current = String /* ProjectSchema.Current */; // original: type Current = ProjectSchema.Current
pub const Info_SOURCE: &str = r#"ProjectSchema.Info"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Info = String; // original interface had only unsupported members
pub const UpdateInput_SOURCE: &str = r#"ProjectSchema.UpdateInput"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type UpdateInput = String /* ProjectSchema.UpdateInput */; // original: type UpdateInput = ProjectSchema.UpdateInput
#[derive(Debug, Clone, Default)]
pub struct NotFoundError {
}

impl NotFoundError {
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Resolved {
    pub previous: Option<ID>,
    pub id: ID,
    pub directory: AbsolutePath,
    pub canonical: AbsolutePath,
    pub vcs: Option<Vcs>,
    pub fs: String /* { readonly exists: (path: string) => Effect.Effect<boolean, unknown> }, */,
    pub input: String /* AbsolutePath, */,
    pub markers: String /* readonly string[] = [".git", ".hg"], */,
    pub rules: String /* Pick<PlatformPath, "dirname" | "join"> = path, */,
    pub now: Option<String /* () => number */>,
    pub archived: Option<bool>,
    pub persist: Option<bool>,
    pub local: Option<bool>,
}
pub const root_SOURCE: &str = r#"Effect.fn("Project.root")(
  function* (
    fs: { readonly exists: (path: string) => Effect.Effect<boolean, unknown> },
    input: AbsolutePath,
    markers: readonly string[] = [".git", ".hg"],
    rules: Pick<PlatformPath, "dirname" | "join"> = path,
  ) {
    for (let current: string = input"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ACTIVATE_INTERVAL_SOURCE: &str = r#"60_000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Options {
    pub now: Option<String /* () => number */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListInput {
    pub archived: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ResolveOptions {
    pub persist: Option<bool>,
    pub local: Option<bool>,
    pub forkIn: Option<String /* Scope.Scope */>,
    pub list: String /* (input?: ListInput) => Effect.Effect<ReadonlyArray<Info>> */,
    pub update: String /* (input: UpdateInput) => Effect.Effect<Info, NotFoundError> */,
    pub activate: String /* (projectID: ID, options?: ActivateOptions) => Effect.Effect<void> */,
    pub resolve: String /* (input: AbsolutePath, options?: ResolveOptions) => Effect.Effect<Resolved> */,
    pub sweep: String /* () => Effect.Effect<void> */,
    pub url: String /* row.icon_url ?? undefined, */,
    pub override: String /* row.icon_url_override ?? undefined, */,
    pub color: String /* row.icon_color ?? undefined, */,
    pub id: String /* row.id, */,
    pub canonical: String /* row.worktree, */,
    pub vcs: String /* row.vcs ?? undefined, */,
    pub name: String /* row.name ?? undefined, */,
    pub commands: String /* row.commands ?? undefined, */,
    pub time: String /* { */,
    pub created: String /* row.time_created, */,
    pub updated: String /* row.time_updated, */,
    pub active: String /* row.time_active, */,
    pub archived: String /* row.time_archived ?? undefined, */,
    pub sandboxes: String /* row.sandboxes, */,
    pub projectID: String /* project.id, */,
    pub directory: String /* project.directory, */,
    pub strategy: String /* project.vcs.type === "git" ? Worktree.StrategyID.make("git") : undefined, */,
    pub previous: String /* project.previous ?? (item.projectID === dirID ? ID.global : dirID), */,
    pub commit: String /* () => */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActivateOptions {
    pub forkIn: Option<String /* Scope.Scope */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub list: String /* (input?: ListInput) => Effect.Effect<ReadonlyArray<Info>> */,
    pub update: String /* (input: UpdateInput) => Effect.Effect<Info, NotFoundError> */,
    pub activate: String /* (projectID: ID, options?: ActivateOptions) => Effect.Effect<void> */,
    pub resolve: String /* (input: AbsolutePath, options?: ResolveOptions) => Effect.Effect<Resolved> */,
    pub sweep: String /* () => Effect.Effect<void> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub fn configured(_options: Options) {
    // return makeGlobalNode({
    //     service: Service,
    //     layer: options?.now ? layer.pipe(Layer.provide(Layer.succeed(Now, options.now))) : layer,
    //     deps: [Bus.node, EnvironmentHost.node, Database.node, FSUtil.node, Git.node, AppProcess.node],
    //   })
}
pub const node_SOURCE: &str = r#"configured()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const sweepNode_SOURCE: &str = r#"makeGlobalNode({
  name: "project-archive-sweep",
  layer: Layer.effectDiscard(
    Effect.gen(function* () {
      const host = yield* EnvironmentHost.Service
      if (!host.available) return
      const project = yield* Service
      yield* project
        .sweep()
        .pipe(
          Effect.ignoreCause({ log: "Error", message: "Project archive sweep failed" }),
          Effect.repeat(Schedule.spaced(SWEEP_INTERVAL)),
          Effect.forkScoped,
        )
    }),
  ),
  deps: [EnvironmentHost.node, node],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#") {}

p time_updated out of the implicit bump.
        .set({ time_active: timestamp, time_updated: sql`${ProjectTable.time_updated}` })
        .where(eq(ProjectTable.id, projectID))
        .returning()
        .get()
        .pipe(Effect.orDie)
      if (row) yield* bus.publish(ProjectSchema.Event.Updated, fromRow(row))
    })
    const activate = (projectID: ID, options?: ActivateOptions): Effect.Effect<void> =>
      Effect.suspend(() => {
        const timestamp = now()
        const last = activated.get(projectID)
        if (last !== undefined && timestamp - last < ACTIVATE_INTERVAL) return Effect.void
        activated.set(projectID, timestamp)
        const write = persistActivate(projectID, timestamp)
        return options?.forkIn ? write.pipe(Effect.forkIn(options.forkIn), Effect.asVoid) : write
      })

    const cached = Effect.fnUntraced(function* (dir: string) {
      return yield* fs.readFileString(path.join(dir, "romacode")).pipe(
        Effect.map((value) => value.trim()),
        Effect.map((value) => (value && !/[\u0000-\u001f\u007f]/.test(value) ? ID.make(value) : undefined)),
        Effect.orElseSucceed(() => undefined),
      )
    })

    const remote = Effect.fnUntraced(function* (repo: Git.Repository) {
      const origin = yield* git.remote.get(repo)
      if (!origin) return undefined
      const normalized = url(origin)
      if (!normalized) return undefined
      return ID.make(Hash.fast(`git-remote:${normalized}`))
    })

    function url(input: string) {
      const value = input.trim()
      if (!value) return undefined

      const parsed = URL.parse(value)
      if (parsed) {
        if (parsed.protocol === "file:") return undefined
        return parts(parsed.hostname, parsed.pathname)
      }
      const scp = value.match(/^([^@/:]+@)?([^/:]+):(.+)$/)
      if (scp) return parts(scp[2], scp[3])
      return undefined
    }

    function parts(host: string, name: string) {
      const pathname = name
        .replace(/^\/+/, "")
        .replace(/\.git\/?$/, "")
        .replace(/\/+$/, "")
      if (!host || !pathname) return undefined
      return `${host.toLowerCase()}/${pathname}`
    }

    const rootCommit = Effect.fnUntraced(function* (repo: Git.Repository) {
      const root = (yield* git.history.rootCommits(repo))[0]
      return root ? ID.make(root) : undefined
    })

    // Failures resolve like dev (no remote / no root / own worktree) but aren't cached.
    const gitDiscover = Effect.fnUntraced(function* (dotGit: AbsolutePath) {
      const repo = yield* git.repo.discover(AbsolutePath.make(path.dirname(dotGit)))
      if (!repo) return { resolved: undefined, cacheable: false }
      let cacheable = true
      const fallback = <A>(value: A) =>
        Effect.orElseSucceed(() => {
          cacheable = false
          return value
        })
      const previous = yield* cached(repo.commonDirectory)
      const id =
        (yield* remote(repo).pipe(fallback(undefined))) ??
        previous ??
        (yield* rootCommit(repo).pipe(fallback(undefined)))
      const canonical =
        repo.gitDirectory === repo.commonDirectory
          ? repo.worktree
          : yield* git.worktree.list(repo).pipe(
              Effect.map((items) => items.find((item) => item.kind === "main")?.directory ?? repo.worktree),
              fallback(repo.worktree),
            )
      const resolved: Resolved = {
        previous,
        id: id ?? directoryID(AbsolutePath.make(yield* fs.resolve(canonical))),
        directory: repo.worktree,
        canonical,
        vcs: { type: "git" as const, store: repo.commonDirectory },
      }
      return { resolved, cacheable }
    })

    // Keyed by `.git` path plus its metadata fingerprint, so repeat resolves spawn no git.
    const gitCache = yield* Cache.make({
      capacity: 512,
      lookup: (key: string) => gitDiscover(AbsolutePath.make(key.slice(0, key.indexOf("\u0000")))),
    })

    // Mercurial identity uses the cached ID or the first root changeset; remote-derived
    // identity (the git `remote()` path) is a follow-up.
    const hgRoot = Effect.fnUntraced(function* (worktree: AbsolutePath) {
      const result = yield* proc
        .run(
          ChildProcess.make("hg", ["log", "-r", "roots(all())", "-T", "{node}\n"], {
            cwd: worktree,
            env: { HGPLAIN: "1" },
            extendEnv: true,
            stdin: "ignore",
          }),
        )
        .pipe(Effect.orElseSucceed(() => undefined))
      if (!result || result.exitCode !== 0) return undefined
      const node = result.stdout
        .toString("utf8")
        .split("\n")
        .map((item) => item.trim())
        .filter(Boolean)
        .toSorted()[0]
      return node ? ID.make(node) : undefined
    })

    const hgDiscover = Effect.fnUntraced(function* (dotHg: AbsolutePath) {
      const worktree = AbsolutePath.make(path.dirname(dotHg))
      const previous = yield* cached(dotHg)
      const id = previous ?? (yield* hgRoot(worktree))
      return {
        previous,
        id: id ?? directoryID(worktree),
        directory: worktree,
        vcs: { type: "hg" as const, store: dotHg },
      }
    })

    const resolve = Effect.fn("Project.resolve")(function* (input: AbsolutePath, options?: ResolveOptions) {
      const local = hostLocal && options?.local !== false
      const save = (project: Resolved) =>
        options?.persist === false ? Effect.succeed(project) : persist(project, local)
      if (!local) {
        return yield* save({
          id: directoryID(input),
          directory: input,
          canonical: input,
          vcs: undefined,
        })
      }
      const directory = AbsolutePath.make(yield* fs.resolve(input))
      const native = yield* fs.up({ targets: [".git", ".hg"], start: directory, mode: "first" }).pipe(
        Effect.map((matches) => matches[0]),
        Effect.orElseSucceed(() => undefined),
      )
      if (native && path.basename(native) === ".git") {
        const d"#;
