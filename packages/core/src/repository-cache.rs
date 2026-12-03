//! Rust counterpart of the TypeScript module `romacode/packages/core/src/repository-cache.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "path"
//   import { Clock, Context, Duration, Effect, Layer, Option, Schema } from "effect"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Git } from "./git.js"
//   import { Global } from "@romacode/util/global"
//   import { Repository } from "./repository.js"
//   import { AbsolutePath } from "./schema.js"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { EffectFlock } from "@romacode/util/effect-flock"
//   import { KV } from "./kv.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Result {
    pub repository: String,
    pub host: String,
    pub remote: String,
    pub localPath: String,
    pub status: String /* "cached" | "cloned" | "refreshed" */,
    pub head: Option<String>,
    pub branch: Option<String>,
}
pub type EnsureInput = String /* {
  readonly reference: Repository.RemoteReference
  /** `daily` throttles existing checkouts */; // original: type EnsureInput = {
  readonly reference: Repository.RemoteReference
  /** `daily` throttles existing checkouts
#[derive(Debug, Clone, Default)]
pub struct InvalidBranchError {
}

impl InvalidBranchError {
}
#[derive(Debug, Clone, Default)]
pub struct CloneFailedError {
}

impl CloneFailedError {
}
#[derive(Debug, Clone, Default)]
pub struct FetchFailedError {
}

impl FetchFailedError {
}
#[derive(Debug, Clone, Default)]
pub struct CheckoutFailedError {
}

impl CheckoutFailedError {
}
#[derive(Debug, Clone, Default)]
pub struct ResetFailedError {
}

impl ResetFailedError {
}
#[derive(Debug, Clone, Default)]
pub struct LockFailedError {
}

impl LockFailedError {
}
#[derive(Debug, Clone, Default)]
pub struct CacheOperationError {
}

impl CacheOperationError {
}
pub type Error = String /* | InvalidBranchError
  | CloneFailedError
  | FetchFailedError
  | CheckoutFailedError
  | ResetFailedError
  | LockFailedError
  | CacheOperationError */; // original: type Error = | InvalidBranchError
  | CloneFailedError
  | FetchFailedError
  | CheckoutFailedError
  | ResetFailedError
  | LockFailedError
  | CacheOperationError
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub ensure: String /* (input: EnsureInput) => Effect.Effect<Result, Error> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const isError_SOURCE: &str = r#"> error is Error = Schema.is(
  Schema.Union([
    InvalidBranchError,
    CloneFailedError,
    FetchFailedError,
    CheckoutFailedError,
    ResetFailedError,
    LockFailedError,
    CacheOperationError,
  ]),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const validateBranch_SOURCE: &str = r#"Effect.fn("RepositoryCache.validateBranch")(function* (branch: string) {
  return yield* Effect.try({
    try: () => Repository.validateBranch(branch),
    catch: (error) => new InvalidBranchError({ branch, message: errorMessage(error) }),
  })
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"makeGlobalNode({
  service: Service,
  layer,
  deps: [EffectFlock.node, FSUtil.node, Git.node, Global.node, KV.node],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Local tracking checkouts for remote Git references, one per remote and
 * branch. Each checkout permanently tracks a single ref: the requested branch
 * when the cache key has one, otherwise the remote default branch. Content
 * follows "newest wins": refresh fetches and hard-resets, so readers may
 * observe the checkout move underneath them.
 */










const Refresh = Schema.Struct({
  attemptedAt: Schema.Number,
})
const refreshInterval = Duration.toMillis(Duration.days(1))

 `true` forces a refresh. */
  readonly refresh?: boolean | "daily"
  readonly branch?: string
}

) {}

) {}

) {}

,
) {}

) {}

) {}

) {}





const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const fs = yield* FSUtil.Service
    const git = yield* Git.Service
    const flock = yield* EffectFlock.Service
    const global = yield* Global.Service
    const kv = yield* KV.Service

    return Service.of({
      ensure: Effect.fn("RepositoryCache.ensure")(function* (input) {
        if (input.branch) yield* validateBranch(input.branch)

        const repository = input.reference.label
        const localPath = Repository.cachePath(global.repos, input.reference, input.branch)
        const key = `repository-cache:${localPath}`
        const cloneTarget = Repository.parse(input.reference.remote) ?? input.reference

        return yield* flock
          .withLock(
            Effect.gen(function* () {
              yield* cacheOperation(fs.ensureDir(path.dirname(localPath)), "ensure cache directory", localPath)

              const existing = yield* git.repo.discover(AbsolutePath.make(localPath))
              const origin = existing
                ? yield* git.remote.get(existing).pipe(Effect.orElseSucceed(() => undefined))
                : undefined
              const originReference = origin ? Repository.parse(origin) : undefined
              // Discovery walks upward, so an enclosing repository with a
              // matching origin could masquerade as the cache entry; reuse
              // requires the checkout to live exactly at the cache path.
              const worktree = existing ? yield* fs.resolve(localPath) : undefined
              const reuse = Boolean(
                existing &&
                  existing.worktree === worktree &&
                  originReference &&
                  Repository.same(originReference, cloneTarget),
              )
              if (!reuse && (yield* fs.existsSafe(localPath))) {
                yield* cacheOperation(fs.remove(localPath, { recursive: true }), "remove stale cache", localPath)
              }

              const now = yield* Clock.currentTimeMillis
              const previous = Option.getOrUndefined(Schema.decodeUnknownOption(Refresh)(yield* kv.get(key)))
              const refresh =
                input.refresh === "daily" ? !previous || now - previous.attemptedAt >= refreshInterval : input.refresh
              const status = !reuse ? ("cloned" as const) : refresh ? ("refreshed" as const) : ("cached" as const)

              if (status !== "cached") {
                // Record attempts before network work so failures obey the same refresh interval.
                yield* kv.set(key, { attemptedAt: now })

                if (status === "cloned") {
                  yield* git.repo
                    .clone({
                      remote: input.reference.remote,
                      directory: AbsolutePath.make(localPath),
                      branch: input.branch,
                    })
                    .pipe(Effect.mapError((error) => new CloneFailedError({ repository, message: error.message })))
                }

                if (status === "refreshed") {
                  if (!existing)
                    return yield* new FetchFailedError({ repository, message: "Repository is unavailable" })
                  yield* git.sync
                    .fetchRemotes(existing)
                    .pipe(Effect.mapError((error) => new FetchFailedError({ repository, message: error.message })))

                  if (input.branch) {
                    yield* git.sync
                      .fetchBranch(existing, { branch: input.branch })
                      .pipe(Effect.mapError((error) => new FetchFailedError({ repository, message: error.message })))
                  }

                  // Checking out the tracked ref before resetting keeps the
                  // checkout self-healing even if it was left on another
                  // branch.
                  const branch = input.branch ?? (yield* git.history.defaultRemoteBranch(existing))
                  if (branch) {
                    yield* git.sync
                      .checkoutRemoteBranch(existing, { branch })
                      .pipe(
                        Effect.mapError(
                          (error) => new CheckoutFailedError({ repository, branch, message: error.message }),
                        ),
                      )
                  }

                  const target = branch ?? (yield* git.history.branch(existing))
                  yield* git.sync
                    .resetHard(existing, target ? `origin/${target}` : "HEAD")
                    .pipe(Effect.mapError((error) => new ResetFailedError({ repository, message: error.message })))
                }
              }

              const checkout = yield* git.repo.discover(AbsolutePath.make(localPath))

              return {
                repository,
                host: input.reference.host,
                remote: input.reference.remote,
                localPath,
                status,
                head: checkout ? yield* git.history.head(checkout) : undefined,
                branch: checkout ? yield* git.history.branch(checkout) : undefined,
              } satisfies Result
            }),
            key,
          )
          .pipe(
            Effect.mapError((error) =>
              isError(error) ? error : new LockFailedError({ localPath, message: e"#;
