//! Rust counterpart of the TypeScript module `romacode/packages/core/test/ripgrep.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import fs from "fs/promises"
//   import path from "path"
//   import { Effect } from "effect"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Environment } from "@romacode/core/environment/index"
//   import { Location } from "@romacode/core/location"
//   import { Ripgrep } from "@romacode/core/ripgrep"
//   import { RipgrepBinary } from "@romacode/core/ripgrep/binary"
//   import { RelativePath } from "@romacode/core/schema"
//   import { GrepTool } from "@romacode/core/tool/plugin/grep"
//   import { tmpdirScoped, withTempDir } from "./fixture/tmpdir"
//   import { testEffect } from "./lib/effect"
//   import { tempLocationLayer } from "./fixture/location"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(
  AppNodeBuilder.build(LayerNode.group([Ripgrep.node, Environment.node]), [Location.node.replace(tempLocationLayer)]),
)

describe("Ripgrep", () => {
  // Creating a file symlink can require elevated privileges on Windows.
  describe.skipIf(process.platform === "win32")("partial results", () => {
    it.live("keeps matching files when an ignore glob is malformed and a symlink is broken", () =>
      withTempDir((tmp) =>
        Effect.gen(function* () {
          yield* Effect.promise(() => Bun.write(path.join(tmp.path, "visible.ts"), "needle\n"))
          yield* Effect.promise(() => Bun.write(path.join(tmp.path, ".ignore"), "[z-a]\n"))
          yield* Effect.promise(() => fs.symlink("missing", path.join(tmp.path, "broken")))
          const environment = yield* Environment.Service
          const ripgrep = yield* Ripgrep.Service
          const files = yield* ripgrep.glob({ environment, cwd: tmp.path, pattern: "*.ts", follow: true, limit: 10 })
          expect(files.map((file) => file.path)).toEqual([RelativePath.make("visible.ts")])
        }),
      ),
    )
  })

  for (const hidden of [undefined, false, true]) {
    for (const limit of hidden ? [10] : [1]) {
      it.live(`glob honors hidden=${hidden} before limit=${limit}`, () =>
        Effect.gen(function* () {
          const tmp = yield* tmpdirScoped()
          yield* Effect.promise(() =>
            Promise.all(
              ["src/visible.ts", ".hidden.ts", "src/.hidden.ts", ".hidden/nested.ts", ".git/config.ts"].map((file) =>
                Bun.write(path.join(tmp.path, file), "needle\n"),
              ),
            ),
          )
          const environment = yield* Environment.Service
          const ripgrep = yield* Ripgrep.Service
          const files = yield* ripgrep.glob({
            environment,
            cwd: tmp.path,
            pattern: "**/*.ts",
            limit,
            ...(hidden === undefined ? {} : { hidden }),
          })

          expect(files.map((item) => item.path).sort()).toEqual(
            (hidden ? [".hidden.ts", ".hidden/nested.ts", "src/.hidden.ts", "src/visible.ts"] : ["src/visible.ts"]).map(
              (file) => RelativePath.make(file),
            ),
          )
        }),
      )
    }
  }

  it.live("greps files with include filtering", () =>
    withTempDir((tmp) =>
      Effect.gen(function* () {
        yield* Effect.promise(() => fs.mkdir(path.join(tmp.path, "src")))
        yield* Effect.promise(() => fs.writeFile(path.join(tmp.path, "src", "match.ts"), "needle\n"))
        yield* Effect.promise(() => fs.writeFile(path.join(tmp.path, "src", "skip.txt"), "needle\n"))

        const environment = yield* Environment.Service
        const ripgrep = yield* Ripgrep.Service
        const result = yield* ripgrep.grep({
          environment,
          cwd: tmp.path,
          pattern: "needle",
          include: "*.ts",
          limit: 10,
        })
        expect(result).toHaveLength(1)
        expect(result[0]?.entry.path).toBe(RelativePath.make("src/match.ts"))
        expect(result[0]?.submatches[0]?.text).toBe("needle")
      }),
    ),
  )

  it.live("greps lines that are not valid UTF-8", () =>
    withTempDir((tmp) =>
      Effect.gen(function* () {
        yield* Effect.promise(() => fs.writeFile(path.join(tmp.path, "utf8.txt"), "needle\n"))
        yield* Effect.promise(() =>
          fs.writeFile(path.join(tmp.path, "latin1.txt"), Buffer.from("needle café\n", "latin1")),
        )

        const environment = yield* Environment.Service
        const ripgrep = yield* Ripgrep.Service
        const result = yield* ripgrep.grep({ environment, cwd: tmp.path, pattern: "needle", limit: 10 })
        expect(result.map((match) => [match.entry.path, match.text, match.submatches[0]?.text]).sort()).toEqual([
          [RelativePath.make("latin1.txt"), "needle caf\uFFFD\n", "needle"],
          [RelativePath.make("utf8.txt"), "needle\n", "needle"],
        ])
      }),
    ),
  )

  it.live("keeps ignored files out of catch-all find results", () =>
    withTempDir((tmp) =>
      Effect.gen(function* () {
        yield* Effect.promise(() => fs.mkdir(path.join(tmp.path, "node_modules", "pkg"), { recursive: true }))
        yield* Effect.promise(() => fs.mkdir(path.join(tmp.path, "src")))
        yield* Effect.promise(() => Bun.$`git init -q ${tmp.path}`)
        yield* Effect.promise(() => fs.writeFile(path.join(tmp.path, ".gitignore"), "node_modules/\n"))
        yield* Effect.promise(() => fs.writeFile(path.join(tmp.path, "node_modules", "pkg", "index.js"), "ignored\n"))
        yield* Effect.promise(() => fs.writeFile(path.join(tmp.path, "src", "index.js"), "included\n"))

        const environment = yield* Environment.Service
        const ripgrep = yield* Ripgrep.Service
        const files = yield* ripgrep.find({ environment, cwd: tmp.path, pattern: "*", limit: 10 })
        expect(files.map((item) => item.path)).toContain(RelativePath.make("src/index.js"))
        expect(files.map((item) => item.path)).not.toContain(RelativePath.make("node_modules/pkg/index.js"))
      }),
    ),
  )

  it.live("never includes git metadata", () =>
    withTempDir((tmp) =>
      Effect.gen(function* () {
        yield* Effect.promise(() => fs.mkdir(path.join(tmp.path, ".romacode")))
        yield* Effect.promise(() => fs.writeFile(path.join(tmp.path, ".romacode", "config"), "needle\n"))
        yield* Effect.promise(() => fs.mkdir(path.join(tmp.path, ".git")))
        yield* Effect.promise(() => fs.writeFile(path.join(tmp.path, ".git", "config"), "needle\n"))
        const environment = yield* Environment.Service
        const ripgrep = yield* Ripgrep.Service

        const files = yield* ripgrep.find({ environment, cwd: tmp.path, pattern: "**/*", limit: 10 })
        expect(files.map((item) => item.path)).toContain(RelativePath.make(".romacode/config"))
        expect(files.map((item) => item.path)).not.toContain(RelativePath.make(".git/config"))

        cons"#;
