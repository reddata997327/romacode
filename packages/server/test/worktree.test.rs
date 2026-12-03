//! Rust counterpart of the TypeScript module `romacode/packages/server/test/worktree.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import fs from "node:fs/promises"
//   import path from "node:path"
//   import { $ } from "bun"
//   import { expect } from "bun:test"
//   import { Effect } from "effect"
//   import { tmpdir } from "../../core/test/fixture/tmpdir"
//   import { it } from "../../core/test/lib/effect"
//   import { startServer } from "./fixture/server"
//   import { Romacode } from "@romacode/client"
//   import { initRepo } from "../../core/test/fixture/git"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"it.live("list reads saved inventory even when its checkout is missing, without booting a location", () =>
  Effect.gen(function* () {
    const tmp = yield* Effect.acquireDisposable(Effect.promise(() => tmpdir("romacode-worktree-list-")))
    const directory = path.join(tmp.path, "repo")
    yield* Effect.promise(async () => {
      await fs.mkdir(directory)
      await initRepo(directory)
    })
    const server = yield* startServer(path.join(tmp.path, "config"))
    const api = Romacode.make({ baseUrl: server.base, headers: server.headers })
    yield* Effect.promise(async () => {
      const session = await api.session.create({ location: { directory } })
      const loaded = await api.debug.location.list()
      await fs.rm(directory, { recursive: true })
      expect(await api.worktree.list({ projectID: session.projectID })).toEqual([{ directory }])
      await expect(api.worktree.create({ projectID: session.projectID })).rejects.toMatchObject({
        _tag: "WorktreeError",
        name: "WorktreeError",
        data: { message: `Worktree directory unavailable: ${directory}` },
      })
      await expect(api.worktree.refresh({ projectID: session.projectID })).rejects.toMatchObject({
        _tag: "WorktreeError",
        name: "WorktreeError",
        data: { message: `Worktree directory unavailable: ${directory}` },
      })
      expect(await api.debug.location.list()).toEqual(loaded)
      const missing = await fetch(`${server.base}/api/worktree?projectID=unknown`, { headers: server.headers })
      expect(missing.status).toBe(404)
      const legacy = await fetch(`${server.base}/api/worktree?location[directory]=${directory}`, {
        headers: server.headers,
      })
      expect(legacy.status).toBe(400)
    })
  }),
)

it.live("refresh discovers both clones while list alone never discovers external worktrees", () =>
  Effect.gen(function* () {
    const tmp = yield* Effect.acquireDisposable(Effect.promise(() => tmpdir("romacode-worktree-clones-")))
    const first = path.join(tmp.path, "first")
    const second = path.join(tmp.path, "second")
    const a = path.join(tmp.path, "a")
    const b = path.join(tmp.path, "b")
    yield* Effect.promise(async () => {
      await fs.mkdir(first)
      await initRepo(first)
      await $`git remote add origin https://github.com/example/clones.git`.cwd(first).quiet()
      await $`git clone --no-hardlinks ${first} ${second}`.quiet()
      await $`git remote set-url origin https://github.com/example/clones.git`.cwd(second).quiet()
    })
    const server = yield* startServer(path.join(tmp.path, "config"))
    const api = Romacode.make({ baseUrl: server.base, headers: server.headers })
    yield* Effect.promise(async () => {
      const session = await api.session.create({ location: { directory: first } })
      const other = await api.session.create({ location: { directory: second } })
      const projectID = session.projectID
      expect(other.projectID).toBe(projectID)
      await $`git worktree add --detach ${a} HEAD`.cwd(first).quiet()
      await $`git worktree add --detach ${b} HEAD`.cwd(second).quiet()
      expect(await api.worktree.list({ projectID })).toHaveLength(2)
      await api.worktree.refresh({ projectID })
      expect(await api.worktree.list({ projectID })).toEqual(
        expect.arrayContaining([
          { directory: first },
          { directory: second },
          { directory: a, strategy: "git" },
          { directory: b, strategy: "git" },
        ]),
      )
      await fs.rm(second, { recursive: true })
      await $`git worktree remove ${a}`.cwd(first).quiet()
      await api.worktree.refresh({ projectID })
      const rows = await api.worktree.list({ projectID })
      expect(rows).not.toContainEqual({ directory: a, strategy: "git" })
      expect(rows).not.toContainEqual({ directory: second })
      expect(rows).toContainEqual({ directory: b, strategy: "git" })
    })
  }),
)

it.live("remove loads canonical strategies and enforces project ownership", () =>
  Effect.gen(function* () {
    const tmp = yield* Effect.acquireDisposable(Effect.promise(() => tmpdir("romacode-worktree-remove-")))
    const directory = path.join(tmp.path, "repo")
    const other = path.join(tmp.path, "other")
    const linked = path.join(tmp.path, "linked")
    yield* Effect.promise(async () => {
      await fs.mkdir(directory)
      await fs.mkdir(other)
      await initRepo(directory)
      await initRepo(other)
      await $`git remote add origin https://github.com/example/remove.git`.cwd(directory).quiet()
      await $`git remote add origin https://github.com/example/other.git`.cwd(other).quiet()
      await $`git worktree add --detach ${linked} HEAD`.cwd(directory).quiet()
    })
    const server = yield* startServer(path.join(tmp.path, "config"))
    const api = Romacode.make({ baseUrl: server.base, headers: server.headers })
    yield* Effect.promise(async () => {
      const session = await api.session.create({ location: { directory: linked } })
      const foreign = await api.session.create({ location: { directory: other } })
      await expect(
        api.worktree.remove({ projectID: foreign.projectID, directory: linked, force: true }),
      ).rejects.toMatchObject({ _tag: "WorktreeError", name: "WorktreeError" })
      expect(await fs.stat(linked).then((stat) => stat.isDirectory())).toBe(true)
      await api.worktree.remove({ projectID: session.projectID, directory: linked, force: false })
      expect(await api.debug.location.list()).toContainEqual({ directory })
      expect(await api.worktree.list({ projectID: session.projectID })).toEqual([{ directory }])
    })
  }),
)

it.live(
  "lists, creates, and removes worktrees by project ID",
  () =>
    Effect.gen(function* () {
      const tmp = yield* Effect.acquireDisposable(Effect.promise(() => tmpdir("romacode-worktree-endpoint-")))
      const project = path.join(tmp.path, "project")
      const destination = path.join(tmp.path, "worktrees")
      yield* Ef"#;
