//! Rust counterpart of the TypeScript module `romacode/packages/core/test/tool-search.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import fs from "fs/promises"
//   import path from "path"
//   import { Effect, Layer } from "effect"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Config } from "@romacode/core/config"
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Environment } from "@romacode/core/environment/index"
//   import { FileSystem } from "@romacode/core/filesystem"
//   import { Flag } from "@romacode/core/flag"
//   import { Location } from "@romacode/core/location"
//   import { FileAccess } from "@romacode/core/file-access"
//   import { Permission } from "@romacode/core/permission"
//   import { Ripgrep } from "@romacode/core/ripgrep"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Session } from "@romacode/core/session"
//   import { GlobTool } from "@romacode/core/tool/plugin/glob"
//   import { GrepTool } from "@romacode/core/tool/plugin/grep"
//   import { Tool } from "@romacode/core/tool"
//   import { location } from "./fixture/location"
//   import { tmpdir, tmpdirScoped, withTempDir } from "./fixture/tmpdir"
//   import { it } from "./lib/effect"
//   import { permissionLayer } from "./lib/permission"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const sessionID = Session.ID.make("ses_search_tool_test")
const searchToolsNode = makeLocationNode({
  name: "test/search-tool-plugins",
  layer: Layer.effectDiscard(Effect.all([registerToolPlugin(GlobTool.Plugin), registerToolPlugin(GrepTool.Plugin)])),
  deps: [
    Config.node,
    Environment.node,
    FileAccess.node,
    Flag.node,
    Location.node,
    Permission.node,
    Ripgrep.node,
    Tool.node,
  ],
})

const withTools = <A, E, R>(
  directory: string,
  body: (registry: Tool.Interface) => Effect.Effect<A, E, R>,
  assertions?: Permission.AssertInput[],
) =>
  Effect.gen(function* () {
    const registry = yield* Tool.Service
    return yield* body(registry)
  }).pipe(
    Effect.provide(
      AppNodeBuilder.build(LayerNode.group([Tool.node, searchToolsNode]), [
        Config.node.replace(Config.testLayer()),
        Location.node.replace(
          Layer.succeed(Location.Service, Location.Service.of(location({ directory: AbsolutePath.make(directory) }))),
        ),
        Permission.node.replace(
          permissionLayer({
            assert: (input) =>
              Effect.sync(() => {
                assertions?.push(input)
              }),
          }),
        ),
      ]),
    ),
  )

const call = (name: "glob" | "grep", input: unknown) => ({
  sessionID,
  ...toolIdentity,
  call: { type: "tool-call" as const, id: `call-${name}`, name, input },
})

describe("search tools", () => {
  for (const name of ["glob", "grep"] as const) {
    it.live(`${name} distinguishes a malformed filename glob from an empty search`, () =>
      withTempDir((tmp) =>
        withTools(tmp.path, (registry) =>
          Effect.gen(function* () {
            yield* Effect.promise(() => Bun.write(path.join(tmp.path, "visible.ts"), "needle\n"))
            const search = (glob: string) =>
              executeTool(
                registry,
                call(name, name === "glob" ? { pattern: glob } : { pattern: "needle", include: glob }),
              )
            expect(yield* search("*.txt")).toMatchObject({ status: "completed", output: [] })
            expect(yield* search("[")).toMatchObject({
              status: "error",
              error: {
                type: "tool.execution",
                message: `Invalid glob in ${name === "glob" ? "pattern" : "include"} '[': unclosed character class; missing ']'`,
              },
            })
          }),
        ),
      ),
    )
  }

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
          yield* withTools(tmp.path, (registry) =>
            Effect.gen(function* () {
              const result = yield* executeTool(
                registry,
                call("glob", { pattern: "**/*.ts", limit, ...(hidden === undefined ? {} : { hidden }) }),
              )
              const expected = hidden
                ? [".hidden.ts", ".hidden/nested.ts", "src/.hidden.ts", "src/visible.ts"]
                : ["src/visible.ts"]

              expect(result.status).toBe("completed")
              expect(result.output).toHaveLength(expected.length)
              expect(result.output).toEqual(
                expect.arrayContaining(expected.map((file) => ({ path: path.normalize(file), type: "file" }))),
              )
              expect(result.metadata).toEqual({ count: expected.length, truncated: false })
              expect(result.content).toHaveLength(1)
              expect(result.content?.[0]?.type === "text" ? result.content[0].text.split("\n").sort() : []).toEqual(
                expected.map((file) => path.join(tmp.path, file)).sort(),
              )
            }),
          )
        }),
      )
    }
  }

  it.live("bounds omitted glob and grep limits", () =>
    withTempDir((tmp) =>
      Effect.gen(function* () {
        yield* Effect.promise(() =>
          Promise.all(
            Array.from({ length: FileSystem.DEFAULT_SEARCH_LIMIT + 1 }, (_, index) =>
              fs.writeFile(path.join(tmp.path, `${index}.txt`), "needle\n"),
            ),
          ),
        )
        yield* withTools(tmp.path, (registry) =>
          Effect.gen(function* () {
            const glob = yield* executeTool(registry, call("glob", { pattern: "*" }))
            const grep = yield* executeTool(registry, call("grep", { pattern: "needle" }))

            expect(glob.metadata).toEqual({ count: FileSystem.DEFAULT_SEARCH_LIMIT, truncated: true })
            expect(grep.metadata).toEqual({ matches: FileSystem.DEFAULT_SEARCH_LIMIT, truncated: true })
            expect(glob.content).toHaveLength(1)
            expect(grep.content).toHaveLength(1)
            const globText = glob.content?.[0]?.type === "text" ? glob.content[0].text : ""
            const grepText = grep.content?.[0]?.type === "text" ? grep.content[0].text : ""
            expect(globText.split("\n")).toHaveLength(FileSystem.DEFAULT_SEARCH_LIMIT + 2)
            expect(globText).toEndWith(
              `(Results are truncated: showing first ${FileSystem.DEFAULT_SEARCH_LIMIT} results. Consider using a more specific path or pattern.)`,
            )
            expect(grepText).toStartWith(`Found ${FileSystem.DEFAULT_SEARCH_LIMIT} matches\n`)
            expect(grepText).toEndWith(
              `(Results are truncated: showing first ${FileSystem.DEFAULT_SEARCH_LIMIT} results. Consider using a more specific path or pattern.)`,
            )
          }),
        )
      }),
    ),
  )

  it.live("rejects an empty grep pattern", () =>
    withTempDir((tmp) =>
      withTools(tmp.path, "#;
