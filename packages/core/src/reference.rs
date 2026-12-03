//! Rust counterpart of the TypeScript module `romacode/packages/core/src/reference.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { Context, Effect, FiberHandle, Layer, Scope, Semaphore } from "effect"
//   import { Reference } from "@romacode/schema/reference"
//   import { Global } from "@romacode/util/global"
//   import { Bus } from "./bus.js"
//   import { Repository } from "./repository.js"
//   import { RepositoryCache } from "./repository-cache.js"
//   import { AbsolutePath } from "./schema.js"
//   import { State } from "./state.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const LocalSource_SOURCE: &str = r#"Reference.LocalSource"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type LocalSource = String /* Reference.LocalSource */; // original: type LocalSource = Reference.LocalSource
pub const GitSource_SOURCE: &str = r#"Reference.GitSource"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type GitSource = String /* Reference.GitSource */; // original: type GitSource = Reference.GitSource
pub const Source_SOURCE: &str = r#"Reference.Source"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Source = String /* Reference.Source */; // original: type Source = Reference.Source
pub const Info_SOURCE: &str = r#"Reference.Info"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Info = String /* Reference.Info */; // original: type Info = Reference.Info
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub list: String /* () => Effect.Effect<Info[]> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const node_SOURCE: &str = r#"makeLocationNode({
  service: Service,
  layer,
  deps: [Global.node, Bus.node, RepositoryCache.node],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Data = {
  sources: Map<string, Source>
}

type Editor = {
  add(name: string, source: Source): void
  remove(name: string): void
  list(): readonly [string, Source][]
  get(name: string): Source | undefined
}





const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const global = yield* Global.Service
    const bus = yield* Bus.Service
    const cache = yield* RepositoryCache.Service
    const scope = yield* Scope.Scope
    const list = (data: Data = state.get()): Info[] =>
      Array.from(data.sources).flatMap(([name, source]) => {
        const info = {
          name,
          source,
          ...(source.description === undefined ? {} : { description: source.description }),
          ...(source.hidden === undefined ? {} : { hidden: source.hidden }),
        }
        if (source.type === "local") return [Info.make({ ...info, path: source.path })]
        const repository = Repository.parse(source.repository)
        if (!repository || !Repository.isRemote(repository)) return []
        if (source.branch) {
          try {
            Repository.validateBranch(source.branch)
          } catch {
            return []
          }
        }
        return [
          Info.make({
            ...info,
            path: AbsolutePath.make(Repository.cachePath(global.repos, repository, source.branch)),
          }),
        ]
      })
    const refresh = Effect.fn("Reference.refresh")(function* () {
      yield* Effect.forEach(
        list(),
        (reference) =>
          Effect.gen(function* () {
            if (reference.source.type !== "git") return
            yield* cache.ensure({
              reference: Repository.parseRemote(reference.source.repository),
              branch: reference.source.branch,
              refresh: "daily",
            })
          }).pipe(
            Effect.catchCause((cause) =>
              Effect.logWarning("failed to materialize reference", { name: reference.name, cause }),
            ),
          ),
        { concurrency: 4, discard: true },
      )
    })
    // Check independently of session activity while Git references exist; the shared cache throttles Git work daily.
    // Serialized so a concurrent add during FiberHandle.clear re-checks list() after interruption finishes.
    const polling = yield* FiberHandle.make<void, never>()
    const pollingLock = Semaphore.makeUnsafe(1)
    const syncPolling = pollingLock.withPermit(
      Effect.suspend(() =>
        list().some((reference) => reference.source.type === "git")
          ? FiberHandle.run(polling, Effect.sleep("1 hour").pipe(Effect.andThen(refresh()), Effect.forever), {
              onlyIfMissing: true,
            })
          : FiberHandle.clear(polling),
      ),
    )

    const state = State.create<Data, Editor>({
      name: "reference",
      initial: () => ({ sources: new Map() }),
      editor: (editor) => ({
        add: (name, source) => editor.sources.set(name, source),
        remove: (name) => editor.sources.delete(name),
        list: () => Array.from(editor.sources),
        get: (name) => editor.sources.get(name),
      }),
      notify: State.changes(list, () =>
        Effect.gen(function* () {
          yield* syncPolling
          yield* refresh().pipe(Effect.forkIn(scope))
          yield* bus.publish(Reference.Event.Updated, {})
        }),
      ),
    })

    return Service.of({
      transform: state.transform,
      reload: state.reload,
      list: Effect.fn("Reference.list")(function* () {
        return list()
      }),
    })
  }),
)"#;
