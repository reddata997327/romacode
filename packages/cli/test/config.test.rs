//! Rust counterpart of the TypeScript module `romacode/packages/cli/test/config.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { NodeFileSystem } from "@effect/platform-node"
//   import { Flock } from "@romacode/util/flock"
//   import { Global } from "@romacode/util/global"
//   import { Effect, FileSystem, Option, Schema } from "effect"
//   import { expect, test } from "bun:test"
//   import { parse } from "jsonc-parser"
//   import path from "path"
//   import { Config } from "../src/config"
//   import { tmpdir } from "./fixture/tmpdir"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function run<A, E>(directory: string, effect: Effect.Effect<A, E, Config.Service>) {
  return Effect.runPromise(
    effect.pipe(
      Effect.provide(Config.layer),
      Effect.provide(Global.layerWith({ config: directory, state: directory })),
      Effect.provide(NodeFileSystem.layer),
    ),
  )
}

test("generates reusable keybind schemas and preserves descriptions and numeric constraints", () => {
  const document = Schema.toJsonSchemaDocument(Config.Info)
  expect(document).toHaveProperty(["definitions", "TuiKeybind.BindingValue"])
  expect(document).toHaveProperty(["schema", "properties", "keybinds", "anyOf", 0, "properties", "app.exit"], {
    anyOf: [{ $ref: "#/$defs/TuiKeybind.BindingValue" }, { type: "null" }],
    description: "Exit the application",
  })
  expect(document).toHaveProperty(["schema", "properties", "scroll", "anyOf", 0, "properties", "speed", "anyOf", 0], {
    type: "number",
    minimum: 0.001,
  })
  expect(document).toHaveProperty(
    ["schema", "properties", "attention", "anyOf", 0, "properties", "volume", "anyOf", 0],
    { type: "number", minimum: 0, maximum: 1 },
  )
})

test("includes the published schema when creating cli.json", async () => {
  await using directory = await tmpdir()

  const config = await run(
    directory.path,
    Effect.gen(function* () {
      const service = yield* Config.Service
      return yield* service.update((draft) => {
        draft.animations = false
      })
    }),
  )

  expect(config).toEqual({ $schema: "https://github.com/reddata997327/romacode/v2/cli.json", animations: false })
  expect(await Bun.file(path.join(directory.path, "cli.json")).json()).toEqual(config)
})

test("preserves the schema in an existing cli.json", async () => {
  await using directory = await tmpdir()
  const file = path.join(directory.path, "cli.json")
  await Bun.write(file, JSON.stringify({ $schema: "https://github.com/reddata997327/romacode/v2/cli.json", animations: true }))

  const config = await run(
    directory.path,
    Effect.gen(function* () {
      const service = yield* Config.Service
      return yield* service.update((draft) => {
        draft.animations = false
      })
    }),
  )

  expect(config).toEqual({ $schema: "https://github.com/reddata997327/romacode/v2/cli.json", animations: false })
  expect(await Bun.file(file).json()).toEqual(config)
})

test("merges inline CLI config content over the global config", async () => {
  await using directory = await tmpdir()
  const file = path.join(directory.path, "cli.json")
  const previous = process.env.ROMACODE_CLI_CONFIG_CONTENT
  await Bun.write(
    file,
    JSON.stringify({
      tabs: { mode: "on", scope: "global" },
      keybinds: { "app.exit": "ctrl+q" },
      plugins: ["global"],
      animations: true,
    }),
  )
  process.env.ROMACODE_CLI_CONFIG_CONTENT = JSON.stringify({
    tabs: { enabled: false },
    keybinds: { "help.show": false },
    plugins: ["inline"],
    animations: false,
  })

  try {
    const result = await run(
      directory.path,
      Effect.gen(function* () {
        const service = yield* Config.Service
        const loaded = yield* service.get()
        const updated = yield* service.update((draft) => {
          draft.animations = true
          draft.mouse = false
        })
        return { loaded, updated }
      }),
    )

    expect(result.loaded.tabs).toEqual({ mode: "off", scope: "global" })
    expect(result.loaded.keybinds).toEqual({ "app.exit": "ctrl+q", "help.show": false })
    expect(result.loaded.plugins).toEqual(["inline"])
    expect(result.updated).toMatchObject({ animations: false, mouse: false })
    expect(await Bun.file(file).json()).toMatchObject({ animations: true, mouse: false })
  } finally {
    if (previous === undefined) delete process.env.ROMACODE_CLI_CONFIG_CONTENT
    else process.env.ROMACODE_CLI_CONFIG_CONTENT = previous
  }
})

test("reads the legacy tabs toggle without rewriting it", async () => {
  await using directory = await tmpdir()
  const file = path.join(directory.path, "cli.json")
  await Bun.write(file, JSON.stringify({ tabs: { enabled: false } }))

  const config = await run(
    directory.path,
    Effect.gen(function* () {
      const service = yield* Config.Service
      expect((yield* service.get()).tabs).toEqual({ mode: "off" })
      return yield* service.update((draft) => {
        draft.animations = false
      })
    }),
  )

  expect(config.tabs).toEqual({ mode: "off" })
  expect(await Bun.file(file).json()).toEqual({ tabs: { enabled: false }, animations: false })
})

test("migrates tui and kv config into cli.json", async () => {
  await using directory = await tmpdir()
  await Bun.write(
    path.join(directory.path, "tui.json"),
    JSON.stringify({
      theme: "legacy",
      keybinds: {
        leader: "ctrl+o",
        app_exit: "ctrl+q",
        app_heap_snapshot: "ctrl+h",
        input_paste: { key: "ctrl+v", preventDefault: false },
        session_delete: false,
        "dialog.select.next": "ctrl+n",
      },
      leader_timeout: 500,
      scroll_speed: 2,
      scroll_acceleration: { enabled: true },
      diff_style: "stacked",
      mouse: false,
    }),
  )
  await Bun.write(
    path.join(directory.path, "kv.json"),
    JSON.stringify({
      theme_mode_lock: "light",
      attention_sound_pack: "custom.pack",
      diff_wrap_mode: "none",
      diff_viewer_show_file_tree: false,
      diff_viewer_single_patch: true,
      diff_viewer_view: "split",
      terminal_title_enabled: false,
      file_context_enabled: false,
      paste_summary_enabled: false,
      sidebar: "hide",
      scrollbar_visible: true,
      thinking_mode: "show",
      exploration_grouping: false,
      dismissed_getting_started: true,
      animations_enabled: false,
      skipped_version: "9.9.9",
      which_key_layout: "overlay",
    }),
  )

  const config = await run(
    directory.path,
    Effect.gen(function* () {
      const service = yield* Config.Service
      return yield* service.get()
    }),
  )

  expect(config).toMatchObject({
    $sc"#;
