//! Rust counterpart of the TypeScript module `romacode/packages/core/test/formatter.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import fs from "fs/promises"
//   import path from "path"
//   import { describe, expect } from "bun:test"
//   import { Deferred, Effect, Fiber } from "effect"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Bus } from "@romacode/core/bus"
//   import { Database } from "@romacode/core/database/database"
//   import { LocationServiceMap } from "@romacode/core/location-services"
//   import { Plugin } from "@romacode/core/plugin"
//   import { SdkPlugins } from "@romacode/core/plugin/sdk"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Info } from "@romacode/schema/config"
//   import { Global } from "@romacode/util/global"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { FileAccess } from "../src/file-access"
//   import { Formatter } from "../src/formatter"
//   import { Location } from "../src/location"
//   import { tempGlobalLayer } from "./fixture/global"
//   import { offlineModels } from "./fixture/models"
//   import { withTempDir } from "./fixture/tmpdir"
//   import { testEffect } from "./lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(
  AppNodeBuilder.build(
    LayerNode.group([Database.node, Bus.node, SdkPlugins.node, LocationServiceMap.node, Global.node]),
    [Global.node.replace(tempGlobalLayer), offlineModels],
  ),
)
type ConfigInput = typeof Info.Encoded

function withTemp<A, E, R>(body: (directory: string) => Effect.Effect<A, E, R>) {
  return withTempDir((tmp) => body(tmp.path))
}

function withFormatter<A, E, R>(
  configured: ConfigInput["formatter"],
  body: (formatter: Formatter.Interface, directory: string) => Effect.Effect<A, E, R>,
) {
  return withTemp((directory) =>
    Effect.promise(() =>
      fs.writeFile(path.join(directory, "romacode.json"), JSON.stringify({ formatter: configured })),
    ).pipe(
      Effect.andThen(
        Effect.gen(function* () {
          const plugins = yield* Plugin.Service
          yield* plugins.awaitActivation
          return yield* body(yield* Formatter.Service, directory)
        }).pipe(
          Effect.scoped,
          Effect.provide(
            LocationServiceMap.Service.get(Location.Ref.make({ directory: AbsolutePath.make(directory) })),
          ),
        ),
      ),
    ),
  )
}

// Formats a file resolved the way a tool resolves it, in the environment of the Location under test.
function format(formatter: Formatter.Interface, file: string) {
  return Effect.gen(function* () {
    const access = yield* FileAccess.Service
    return yield* formatter.file(yield* access.resolve({ path: file }))
  })
}

function append(expression: string) {
  return [process.execPath, "-e", `require('fs').appendFileSync(process.argv.at(-1), ${expression})`, "$FILE"]
}

const markdown = { command: append("'md'"), extensions: [".md"] }
const project = { command: append("'project'"), extensions: [".project"] }

// Writes formatter config layers from lowest to highest priority: global, project, then project .romacode.
function withLayers<A, E, R>(
  layers: ConfigInput["formatter"][],
  body: (formatter: Formatter.Interface, directory: string) => Effect.Effect<A, E, R>,
) {
  return withTemp((directory) =>
    Effect.gen(function* () {
      const global = yield* Global.Service
      yield* Effect.promise(async () => {
        await fs.mkdir(path.join(directory, ".romacode"))
        const files = [
          path.join(global.config, "romacode.jsonc"),
          path.join(directory, "romacode.json"),
          path.join(directory, ".romacode", "romacode.jsonc"),
        ]
        await Promise.all(layers.map((formatter, index) => fs.writeFile(files[index], JSON.stringify({ formatter }))))
      })
      return yield* Effect.gen(function* () {
        const plugins = yield* Plugin.Service
        yield* plugins.awaitActivation
        return yield* body(yield* Formatter.Service, directory)
      }).pipe(
        Effect.scoped,
        Effect.provide(LocationServiceMap.Service.get(Location.Ref.make({ directory: AbsolutePath.make(directory) }))),
      )
    }),
  )
}

const layered: { name: string; layers: ConfigInput["formatter"][]; expected: Record<string, string | false> }[] = [
  {
    name: "keeps lower formatters when a higher config adds another",
    layers: [{ markdown }, undefined, { project }],
    expected: { "test.md": "md", "test.project": "project" },
  },
  {
    name: "inherits omitted fields and replaces supplied arrays",
    layers: [
      { markdown: { command: append("'A'"), extensions: [".md", ".project"] } },
      { markdown: { command: append("'B'"), extensions: [".project"] } },
    ],
    expected: { "test.md": false, "test.project": "B" },
  },
  {
    name: "merges environment variables by key",
    layers: [
      {
        markdown: {
          ...markdown,
          command: append("process.env.FIRST + process.env.SECOND"),
          environment: { FIRST: "global", SECOND: "global" },
        },
      },
      { markdown: { environment: { SECOND: "project" } } },
    ],
    expected: { "test.md": "globalproject" },
  },
  {
    name: "keeps a lower disable through overrides that omit it",
    layers: [{ markdown: { ...markdown, disabled: true } }, { markdown: { command: append("'override'") }, project }],
    expected: { "test.md": false, "test.project": "project" },
  },
  {
    name: "re-enables a lower disabled formatter",
    layers: [{ markdown: { ...markdown, disabled: true } }, { markdown: { disabled: false } }],
    expected: { "test.md": "md" },
  },
  {
    name: "keeps lower formatters through an empty object",
    layers: [{ markdown }, {}],
    expected: { "test.md": "md" },
  },
  {
    name: "clears lower formatters before a later object when a higher config is true",
    layers: [{ markdown }, true, { project }],
    expected: { "test.md": false, "test.project": "project" },
  },
  {
    name: "enables only formatters configured after false",
    layers: [{ markdown }, false, { project }],
    expected: { "test.md": false, "test.project": "project" },
  },
]

describe("Formatter", () => {
  layered.forEach((entry) =>
    it.live(entry.name, () =>
      withLayers(entry.layers, (formatter, directory) =>
        Effect.forEach(Object.entries(entry.expected), ([name, expected]) =>
          Effect.gen(function* () {
            const file = path.join(directory, name)
            yield* Effect.promise(() => fs.writeFile(file, ""))
            const formatted = yield* format(formatter, file)
            expect(formatted && (yield* Effect.promise(() => fs.readFile(file, "utf8")))).toBe(expected)
          }),
        ),
      ),
    ),
  )
  ;[
    { file: "test.match", extension: ".match", matches: true },
    { file: "test.other", extension: ".match", matches: false },
    { file: "test.MATCH", extension: ".match", matches: false },
    { file: ".match", extension: ".match", matches: false },
    { file: ".match", extension: "", matches: true },
    { file: "README", extension: "", matches: true },
    { file: "test.part.match", extension: ".part.match", matches: false },
  ].forEach((entry) =>
    it.live(`mat"#;
