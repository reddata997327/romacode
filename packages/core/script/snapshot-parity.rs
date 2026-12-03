//! Rust counterpart of the TypeScript module `romacode/packages/core/script/snapshot-parity.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { $ } from "bun"
//   import crypto from "crypto"
//   import fs from "fs/promises"
//   import os from "os"
//   import path from "path"
//   import { Effect, Layer, Logger, ManagedRuntime } from "effect"
//   import { AppNodeBuilder } from "../src/effect/app-node-builder"
//   import { Location } from "../src/location"
//   import { AbsolutePath, RelativePath } from "../src/schema"
//   import { Snapshot } from "../src/snapshot"
//   import { Global } from "@romacode/util/global"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Differential corpus for the snapshot engine. Run the same file from two worktrees
 * and compare the JSON: tree IDs, changed-file lists, diffs, and post-restore
 * worktree digests must be byte-identical.
 *
 *   bun run script/snapshot-parity.ts <result.json> [scenario...]
 */











const root = path.join(process.env.SNAPSHOT_BENCH_ROOT ?? os.tmpdir(), "romacode-snapshot-parity")

// User-level Git configuration reaches every snapshot command, so the corpus runs under several.
const variants: Record<string, string | undefined> = {
  user: undefined,
  empty: "",
  "split index": "[core]\n\tsplitIndex = true\n",
  "skip hash": "[index]\n\tskipHash = true\n[feature]\n\tmanyFiles = true\n",
  "autocrlf and no untracked cache": "[core]\n\tautocrlf = true\n\tuntrackedCache = false\n",
  fsmonitor: "[core]\n\tfsmonitor = true\n",
  "template hook": "[init]\n\ttemplateDir = TEMPLATE\n",
}
const variant = process.env.PARITY_CONFIG ?? "user"
if (variants[variant] !== undefined) {
  await fs.mkdir(root, { recursive: true })
  const template = path.join(root, `template-${process.pid}`)
  await fs.mkdir(path.join(template, "hooks"), { recursive: true })
  await fs.writeFile(path.join(template, "hooks", "post-checkout"), '#!/bin/sh\necho "checkout $3" > .hooklog\n', {
    mode: 0o755,
  })
  // Stores are created with `git init`, so template ignore rules must keep applying to them.
  await fs.mkdir(path.join(template, "info"), { recursive: true })
  await fs.writeFile(path.join(template, "info", "exclude"), "template-ignored/\n")
  const config = path.join(root, `gitconfig-${process.pid}`)
  await fs.writeFile(config, variants[variant]!.replace("TEMPLATE", template))
  process.env.GIT_CONFIG_GLOBAL = config
}

const env = {
  ...process.env,
  GIT_ALLOW_PROTOCOL: "file",
  GIT_AUTHOR_NAME: "Parity",
  GIT_AUTHOR_EMAIL: "parity@romacode.test",
  GIT_COMMITTER_NAME: "Parity",
  GIT_COMMITTER_EMAIL: "parity@romacode.test",
  GIT_AUTHOR_DATE: "2026-01-01T00:00:00Z",
  GIT_COMMITTER_DATE: "2026-01-01T00:00:00Z",
}

type Context = {
  readonly dir: string
  readonly write: (file: string, content: string | Uint8Array) => Promise<void>
  readonly remove: (file: string) => Promise<void>
  readonly git: (args: string[], cwd?: string) => Promise<string>
  readonly capture: (label: string, location?: string) => Promise<void>
  readonly files: (from: string, to: string) => Promise<void>
  readonly diff: (from: string, to: string, paths?: string[]) => Promise<void>
  readonly restore: (label: string, files: Record<string, string>) => Promise<void>
  readonly digest: (label: string) => Promise<void>
}

type Scenario = (ctx: Context) => Promise<void>

const commit = async (ctx: Context, message = "initial") => {
  await ctx.git(["add", "-A"])
  await ctx.git(["commit", "-q", "--no-gpg-sign", "--allow-empty", "-m", message])
}

const scenarios: Record<string, Scenario> = {
  async basic(ctx) {
    await ctx.write("a.txt", "a\n")
    await ctx.write("b.txt", "b\n")
    await ctx.write("dir/c.txt", "c\n")
    await commit(ctx)
    await ctx.capture("t0")
    await ctx.write("a.txt", "a2\n")
    await ctx.remove("b.txt")
    await ctx.write("dir/new.txt", "new\n")
    await ctx.capture("t1")
    await ctx.capture("t1-again")
    await ctx.files("t0", "t1")
    await ctx.diff("t0", "t1")
    await ctx.diff("t0", "t1", ["a.txt"])
    await ctx.restore("undo", { "a.txt": "t0", "b.txt": "t0", "dir/new.txt": "t0" })
    await ctx.capture("t2")
    await ctx.files("t0", "t2")
  },

  async "rename directory"(ctx) {
    for (let i = 0; i < 20; i++) await ctx.write(`src/f${i}.ts`, `${i}\n`)
    await commit(ctx)
    await ctx.capture("t0")
    await fs.rename(path.join(ctx.dir, "src"), path.join(ctx.dir, "lib"))
    await ctx.capture("t1")
    await ctx.files("t0", "t1")
    await ctx.diff("t0", "t1")
  },

  async "file becomes directory"(ctx) {
    await ctx.write("a", "file\n")
    await ctx.write("keep.txt", "keep\n")
    await commit(ctx)
    await ctx.capture("t0")
    await ctx.remove("a")
    await ctx.write("a/b", "nested\n")
    await ctx.capture("t1")
    await ctx.files("t0", "t1")
    await ctx.restore("undo", { a: "t0", "a/b": "t0" })
    await ctx.capture("t2")
  },

  async "directory becomes file"(ctx) {
    await ctx.write("d/x", "x\n")
    await ctx.write("d/y", "y\n")
    await commit(ctx)
    await ctx.capture("t0")
    await ctx.remove("d")
    await ctx.write("d", "file now\n")
    await ctx.capture("t1")
    await ctx.files("t0", "t1")
    await ctx.restore("undo", { "d/x": "t0", "d/y": "t0", d: "t0" })
    await ctx.capture("t2")
  },

  async "embedded repository"(ctx) {
    await ctx.write("top.txt", "top\n")
    await commit(ctx)
    await ctx.capture("t0")
    await ctx.write("sub/inner.txt", "inner\n")
    await ctx.git(["init", "-q"], path.join(ctx.dir, "sub"))
    await ctx.git(["add", "-A"], path.join(ctx.dir, "sub"))
    await ctx.git(["commit", "-q", "--no-gpg-sign", "-m", "inner"], path.join(ctx.dir, "sub"))
    await ctx.capture("t1")
    await ctx.write("sub/inner.txt", "changed\n")
    await ctx.capture("t2")
    await ctx.git(["commit", "-q", "--no-gpg-sign", "-am", "inner 2"], path.join(ctx.dir, "sub"))
    await ctx.capture("t3")
    await ctx.files("t0", "t3")
    await ctx.diff("t0", "t3")
  },

  async symlinks(ctx) {
    await ctx.write("target.txt", "target\n")
    await ctx.write("dir/inside.txt", "inside\n")
    await ctx.write("plain.txt", "plain\n")
    await commit(ctx)
    await ctx.capture("t0")
    await fs.symlink("target.txt", path.join(ctx.dir, "link"))
    await fs.symlink("dir", path.join(ctx.dir, "dirlink"))
    await fs.symlink("missing", path.join(ctx.dir, "dangling"))
    await ctx.remove("plain.txt")
    await fs.symlink("target.txt", path.join(ctx.dir, "plain.txt"))
    await ctx.capture("t1")
    await ctx.write("target.txt", "target 2\n")
    await ctx.capture("t2")
    await ctx.files("t0", "t2")
    await ctx.diff("t0", "t2")
    await ctx.restor"#;
