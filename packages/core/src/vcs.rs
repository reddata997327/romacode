//! Rust counterpart of the TypeScript module `romacode/packages/core/src/vcs.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "path"
//   import { Cause, Context, Effect, FiberSet, Layer, Schema, Semaphore, Stream } from "effect"
//   import type { VcsDefinition, VcsEditor } from "@romacode/plugin/effect/vcs"
//   import { FileDiff } from "@romacode/schema/file-diff"
//   import { FileSystem } from "@romacode/schema/filesystem"
//   import { Base, BranchList, FileStatus, Info, Mode, Untracked } from "@romacode/schema/vcs"
//   import { VcsEvent } from "@romacode/schema/vcs-event"
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Environment } from "./environment/index.js"
//   import { Location } from "./location.js"
//   import { Project } from "./project.js"
//   import { Bus } from "./bus.js"
//   import { State } from "./state.js"
//   import { emptyPatch, MAX_TOTAL_PATCH_BYTES, PATCH_CONTEXT_LINES } from "./vcs/patch.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct DiffError {
}

impl DiffError {
}
#[derive(Debug, Clone, Default)]
pub struct InitializeError {
}

impl InitializeError {
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiffOptions {
    pub context: Option<f64>,
    pub base: Option<String>,
    pub untracked: Option<Untracked>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BranchOptions {
    pub search: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Adapter {
    pub info: String /* () => Effect.Effect<Info> */,
    pub base: Option<String /* () => Effect.Effect<Base | null, DiffError> */>,
    pub branches: String /* (options?: BranchOptions) => Effect.Effect<BranchList> */,
    pub status: String /* () => Effect.Effect<FileStatus[]> */,
    pub diff: String /* (mode: Mode, options?: DiffOptions) => Effect.Effect<FileDiff.Info[], DiffError> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub base: String /* () => Effect.Effect<Base | null, DiffError> */,
    pub initialize: String /* (providerID: string) => Effect.Effect<void, InitializeError> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const node_SOURCE: &str = r#"makeLocationNode({
  service: Service,
  layer: layer,
  deps: [Environment.node, FSUtil.node, Location.node, Bus.node],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export { Base, BranchList, FileStatus, Info, Mode, Untracked }

) {}

) {}









interface Data {
  readonly providers: Map<string, VcsDefinition>
  selection?: string
}



const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const environment = yield* Environment.Service
    const fs = yield* FSUtil.Service
    const location = yield* Location.Service
    const bus = yield* Bus.Service
    const root = yield* Effect.scope
    const fork = yield* FiberSet.makeRuntime<never, void, never>()
    const vcs = location.vcs
    const current: { info: Info } = { info: { branch: {} } }
    const refreshLock = Semaphore.makeUnsafe(1)
    const scope = {
      directory: location.directory,
      worktree: location.project.directory,
      canonical: location.project.canonical,
      ...(vcs ? { store: vcs.store } : {}),
    }
    const decodeInfo = Schema.decodeUnknownEffect(Schema.toType(Info))
    const decodeBase = Schema.decodeUnknownEffect(Schema.NullOr(Base))
    const decodeBranches = Schema.decodeUnknownEffect(BranchList)
    const decodeStatus = Schema.decodeUnknownEffect(Schema.Array(FileStatus))
    const decodeDiff = Schema.decodeUnknownEffect(Schema.Array(FileDiff.Info))
    const state: State.Interface<Data, VcsEditor> = State.create<Data, VcsEditor>({
      name: "vcs",
      initial: () => ({ providers: new Map() }),
      editor: (editor) => ({
        add: (provider) => editor.providers.set(provider.id, provider),
        default: {
          get: () => editor.selection,
          set: (selection) => (editor.selection = selection),
        },
      }),
      notify: () => State.reconcile(root, fork, () => refresh()),
    })
    const selected = () => {
      const value = state.get()
      const id = value.selection ?? vcs?.type
      return id ? value.providers.get(id) : undefined
    }
    const protect = <A>(provider: VcsDefinition, operation: string, effect: Effect.Effect<A, unknown>, fallback: A) =>
      effect.pipe(
        Effect.catchCause((cause) =>
          Cause.hasInterrupts(cause)
            ? Effect.failCause(cause).pipe(Effect.orDie)
            : Effect.logWarning("vcs provider failed", { provider: provider.id, operation, cause }).pipe(
                Effect.as(fallback),
              ),
        ),
      )
    const review = <A>(provider: VcsDefinition, operation: "base" | "diff", effect: Effect.Effect<A, unknown>) =>
      effect.pipe(
        Effect.catchCause((cause) => {
          if (Cause.hasInterrupts(cause)) return Effect.failCause(cause).pipe(Effect.orDie)
          const error = Cause.squash(cause)
          return Effect.logWarning("vcs provider failed", { provider: provider.id, operation, cause }).pipe(
            Effect.andThen(
              Effect.fail(
                error instanceof DiffError
                  ? error
                  : new DiffError({
                      message:
                        operation === "base"
                          ? "VCS provider could not resolve a review base"
                          : "VCS provider could not produce a diff",
                    }),
              ),
            ),
          )
        }),
      )
    const refresh = Effect.fn("Vcs.refresh")(function* () {
      const changed = yield* Effect.gen(function* () {
        const provider = selected()
        const next: Info = provider
          ? {
              ...(yield* protect(provider, "info", provider.info(scope).pipe(Effect.flatMap(decodeInfo)), {
                branch: {},
              })),
              provider: provider.id,
            }
          : { branch: {} }
        const changed = current.info.branch.current !== next.branch.current
        current.info = next
        return changed
      }).pipe(Semaphore.withPermit(refreshLock))
      if (!changed) return
      // Legacy listeners can publish nested updates before streams and SSE receive
      // this event. Re-announce the latest branch if publication was overtaken.
      while (true) {
        const branch = current.info.branch.current
        yield* bus.publish(VcsEvent.BranchUpdated, { branch })
        if (branch === current.info.branch.current) return
      }
    })

    if (vcs && environment.local) {
      const store = yield* fs.realPath(vcs.store).pipe(Effect.orElseSucceed(() => vcs.store))
      const isBranchMetadata =
        vcs.type === "git"
          ? (file: string) => path.basename(file) === "HEAD" && FSUtil.contains(store, file)
          : (file: string) => path.resolve(file) === path.join(store, "branch")
      yield* bus.subscribe(FileSystem.Event.Changed).pipe(
        Stream.filter((event) => isBranchMetadata(event.data.file)),
        Stream.runForEach((event) =>
          refresh().pipe(
            Effect.catchCauseIf(
              (cause) => !Cause.hasInterrupts(cause),
              (cause) => Effect.logWarning("vcs refresh failed", { file: event.data.file, cause }),
            ),
            Effect.withSpan("Vcs.refreshBranch", { attributes: { file: event.data.file } }),
          ),
        ),
        Effect.forkScoped({ startImmediately: true }),
      )
    }

    return Service.of({
      transform: state.transform,
      reload: state.reload,
      initialize: Effect.fn("Vcs.initialize")(function* (providerID: string) {
        if (!environment.available) return yield* new InitializeError({ kind: "unsupported" })
        const type = yield* Environment.typeFollowing(environment.files, location.project.directory).pipe(
          Effect.catchTags({
            "Environment.NotFound": () => Effect.undefined,
            "Environment.Failed": () => Effect.fail(new InitializeError({ kind: "failed" })),
          }),
        )
        if (type !== "directory") return yield* new InitializeError({ kind: "missing" })
        if (
          yield* Project.root(
            { exists: (target) => Environment.exists(environment.files, target) },
            location.project.directory,
            undefined,
            e"#;
