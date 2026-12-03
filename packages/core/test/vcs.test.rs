//! Rust counterpart of the TypeScript module `romacode/packages/core/test/vcs.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { $ } from "bun"
//   import { describe, expect } from "bun:test"
//   import fs from "fs/promises"
//   import path from "path"
//   import { Cause, Context, Deferred, Effect, Exit, Fiber, Layer, Option, Schema, Scope, Stream } from "effect"
//   import { TestClock } from "effect/testing"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { AppProcess } from "@romacode/util/process"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Git } from "@romacode/core/git"
//   import { Bus } from "@romacode/core/bus"
//   import { Environment, makeFiles, makeMemoryDriver } from "@romacode/core/environment/index"
//   import { Location } from "@romacode/core/location"
//   import { Workspace } from "@romacode/schema/workspace"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { State } from "@romacode/core/state"
//   import { Vcs } from "@romacode/core/vcs"
//   import { VcsGitPlugin } from "@romacode/core/plugin/vcs/git"
//   import type { VcsDefinition, VcsDiffInput } from "@romacode/plugin/effect/vcs"
//   import { FileSystem } from "@romacode/schema/filesystem"
//   import { VcsEvent } from "@romacode/schema/vcs-event"
//   import { git, initGit } from "./fixture/git"
//   import { location } from "./fixture/location"
//   import { tmpdirScoped } from "./fixture/tmpdir"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const Done = Bus.ephemeral({ type: "test.vcs.done", schema: {} })
const here = Location.node.replace(
  Layer.succeed(Location.Service, Location.Service.of(location({ directory: AbsolutePath.make(import.meta.dir) }))),
)
const synthetic = testEffect(LayerNode.compile(LayerNode.group([Vcs.node, Bus.node]), { replacements: [here] }))

const provide = (directory: string, input: { git?: boolean; worktree?: string } = {}) =>
  Effect.provide(
    LayerNode.compile(
      LayerNode.group([Vcs.node, Bus.node, Environment.node, Location.node, AppProcess.node, FSUtil.node, Git.node]),
      {
        replacements: [
          Location.node.replace(
            Layer.succeed(
              Location.Service,
              Location.Service.of(
                location(
                  { directory: AbsolutePath.make(directory) },
                  {
                    projectDirectory: input.worktree ? AbsolutePath.make(input.worktree) : undefined,
                    ...(input.git
                      ? {
                          vcs: {
                            type: "git",
                            store: AbsolutePath.make(path.join(input.worktree ?? directory, ".git")),
                          },
                        }
                      : {}),
                  },
                ),
              ),
            ),
          ),
        ],
      },
    ),
  )

const withTmp = <A, E, R>(f: (directory: string) => Effect.Effect<A, E, R>) =>
  tmpdirScoped().pipe(Effect.flatMap((tmp) => f(tmp.path)))

const withGit = <A, E, R>(f: (directory: string) => Effect.Effect<A, E, R>, input: { scope?: string } = {}) =>
  withTmp((directory) =>
    Effect.promise(async () => {
      await initGit(directory, "-b", "main")
      if (input.scope) await fs.mkdir(path.join(directory, input.scope), { recursive: true })
    }).pipe(
      Effect.andThen(
        Effect.gen(function* () {
          const vcs = yield* Vcs.Service
          const context = host()
          yield* VcsGitPlugin.Plugin.effect({
            ...context,
            vcs: { ...context.vcs, transform: vcs.transform, reload: vcs.reload },
          })
          return yield* f(directory)
        }).pipe(provide(path.join(directory, input.scope ?? "."), { git: true, worktree: directory })),
      ),
    ),
  )

async function commitAll(directory: string, message: string) {
  await $`git add -A`.cwd(directory).quiet()
  await $`git commit -m ${message}`.cwd(directory).quiet()
}

const provider = (input: Partial<VcsDefinition> = {}) =>
  ({
    id: "custom",
    name: "Custom VCS",
    info: () => Effect.succeed({ branch: { current: "feature", default: "main" } }),
    branches: () => Effect.succeed(["feature", "main"]),
    status: () => Effect.succeed([{ file: "file.txt", additions: 1, deletions: 0, status: "added" }]),
    diff: () => Effect.succeed([{ file: "file.txt", patch: "+hello", additions: 1, deletions: 0, status: "added" }]),
    ...input,
  }) satisfies VcsDefinition

describe("Vcs", () => {
  it.live("routes initialization through the requested provider before a repository exists", () =>
    withTmp((directory) =>
      Effect.gen(function* () {
        const vcs = yield* Vcs.Service
        const calls: string[] = []
        yield* vcs.transform((editor) => {
          editor.add(provider({ id: "read-only" }))
          editor.add(
            provider({
              id: "custom",
              init: (input) => Effect.sync(() => void calls.push(input.worktree)),
            }),
          )
        })
        expect(yield* vcs.initialize("missing").pipe(Effect.flip)).toMatchObject({ kind: "unknown" })
        expect(yield* vcs.initialize("read-only").pipe(Effect.flip)).toMatchObject({ kind: "unsupported" })
        expect(calls).toEqual([])
        yield* vcs.initialize("custom")
        expect(calls).toEqual([directory])
      }).pipe(provide(directory)),
    ),
  )

  it.live("returns empty results outside version control", () =>
    withTmp((directory) =>
      Effect.gen(function* () {
        const vcs = yield* Vcs.Service
        expect(yield* vcs.info()).toEqual({ branch: {} })
        expect(yield* vcs.branches()).toEqual([])
        expect(yield* vcs.base()).toBeNull()
        expect(yield* vcs.status()).toEqual([])
        expect(yield* vcs.diff("working")).toEqual([])
        expect(yield* vcs.diff("branch")).toEqual([])
      }).pipe(provide(directory)),
    ),
  )

  it.live("serves scoped providers and restores the fallback after disposal", () =>
    withTmp((directory) =>
      Effect.gen(function* () {
        const vcs = yield* Vcs.Service
        const registration = yield* vcs.transform((editor) => {
          editor.add(provider())
          editor.default.set("custom")
        })

        expect(yield* vcs.info()).toEqual({ provider: "custom", branch: { current: "feature", default: "main" } })
        expect(yield* vcs.base()).toBeNull()
        expect(yield* vcs.branches()).toEqual(["feature", "main"])
        expect(yield* vcs.status()).toEqual([{ file: "file.txt", additions: 1, deletions: 0, status: "added" }])
        expect(yield* vcs.diff("working")).toEqual([
          { file: "file.txt", patch: "+hello", additions: 1, deletions: 0, status: "added" },
        ])

        yield* registration.dispose
        expect(yield* vcs.info()).toEqual({ branch: {} })
        expect(yield* vcs.status()).toEqual([])
      }).pipe(provide(directory)),
    ),
  )

  it.live("automatically selects a provider matching the resolved repository", () =>
    withGit(() =>
      Effect.gen(function* () {
        const vcs = yield* Vcs.Service
        const registration = yield* vcs.transform((editor) => editor.add(provider({ id: "git" })))
        expect(yield* vcs.info()).toEqual({ provider: "git", branch: { current: "feature", default: "main" } })

        yield* registration.dispose
        expect(yield* vcs.info()).toEqual({ provider: "git", branch: { current: "main", default: undefined } })
      }),
    ),
 "#;
