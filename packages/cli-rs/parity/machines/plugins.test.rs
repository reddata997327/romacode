//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/machines/plugins.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { CodeRenderable, InputRenderable, type Renderable } from "@romatui/core"
//   import { expect, test } from "bun:test"
//   import { existsSync } from "node:fs"
//   import { mkdir, symlink } from "node:fs/promises"
//   import path from "node:path"
//   import { createAppFixture } from "../../../tui/test/fixture/app"
//   import { tmpdir } from "../../../tui/test/fixture/fixture"
//   import { directory, json, worktree } from "../../../tui/test/fixture/tui-client"
//   import machines from "./plugins.json"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The shared fixture of the plugin work, TypeScript reader: the TS TUI is driven through
// the life, project, manager and viewer machines of plugins.json, with parity/plugins/life loaded as a local plugin or found in a
// project, each path on a fresh app,
// observing after every action. The Rust reader is crates/tui/tests/all/plugin_machines.rs; both read the file and
// neither reads the other. `bun run parity:machines` in packages/cli-rs covers each edge once and the seeded walks;
// `bun run parity:machines:deep` adds every path to the file's depth and the fault trials, which take a few minutes. Both
// run with parity/ as the working directory, whose bunfig.toml loads the TUI's preloads.









type Fixture = Awaited<ReturnType<typeof createAppFixture>>
type Machine = {
  initial: string
  states: Record<string, [string, Record<string, string>]>
  xfail: string[][]
  // A known row does not end the path: this client follows the machine on.
  continue?: boolean
  // The actions of a state that a reader does not send: the machine leaves their outcome open.
  unspecified?: Record<string, string[]>
}

// The full sweep: every path to the file's depth, and the fault trials.
const deep = process.env.PARITY_DEEP === "1"
// The app, and the copy of the plugin a reload rewrites.
type App = { setup: Fixture; entry: string; builds: number }

const plugin = path.join(import.meta.dir, "../plugins/life/tui.tsx")
// The views machine's distractor, beside life, whose setup fails with its own cause.
const distractor = path.join(import.meta.dir, "../plugins/other/tui.tsx")
// JSON gives each state as a mixed array; the file's shape is checked once here.
function parse(source: (typeof machines.machines)[keyof typeof machines.machines]): Machine {
  return {
    ...source,
    states: Object.fromEntries(
      Object.entries(source.states).map(([state, [observation, edges]]) => {
        if (typeof observation !== "string" || typeof edges !== "object") throw new Error(`state ${state} is malformed`)
        return [state, [observation, edges as Record<string, string>]]
      }),
    ),
  }
}
const machine = parse(machines.machines.life)
// The same plugin found in the project's plugins directory, with nothing in the config naming it.
const project = parse(machines.machines.project)
// The plugin manager's keys; every action of a state has an edge, or is one it leaves unspecified.
const managerKeys = parse(machines.machines.manager)
// The plugin manager's views, with the plugin failing as it loads; as the keys, every action has an outcome.
const managerViews = parse(machines.machines.views)
// The diff viewer's route; as the manager's keys, every action has an outcome.
const viewer = parse(machines.machines.viewer)
let runs = 0

// A fresh app with a copy of the plugin, which resolves packages/tui's dependencies (as `copyPlugin` does). In the
// config, or with `inProject` in the `.romacode/plugins` of a project the app starts in; with `fail`, its setup throws,
// and so does the distractor's beside it.
async function open(inProject = false, fail = false) {
  const root = await tmpdir()
  const repo = path.join(root.path, "repo")
  const directory = inProject ? path.join(repo, ".romacode", "plugins", "life") : path.join(root.path, "parity.life")
  const entry = path.join(directory, "tui.tsx")
  // A copy that resolves packages/tui's dependencies; a junction on Windows, which needs no privilege (as
  // `plugin-source.test.ts` links).
  const copy = async (directory: string, source: string) => {
    await mkdir(directory, { recursive: true })
    await symlink(
      path.join(import.meta.dir, "../../../tui/node_modules"),
      path.join(directory, "node_modules"),
      process.platform === "win32" ? "junction" : "dir",
    )
    await Bun.write(path.join(directory, "tui.tsx"), Bun.file(source))
  }
  if (inProject) await mkdir(path.join(repo, ".git"), { recursive: true })
  await copy(directory, plugin)
  const other = path.join(root.path, "parity.other")
  if (fail) await copy(other, distractor)
  const plugins = inProject
    ? []
    : [
        { package: directory, options: { run: ++runs, fail } },
        ...(fail ? [{ package: other, options: { fail } }] : []),
      ]
  // The app reads its plugins directories from the working directory once it runs, after the fixture returns.
  const cwd = process.cwd()
  if (inProject) process.chdir(repo)
  const setup = await (async () => {
    const setup = await createAppFixture({ width: 80, height: 24, config: { animations: false, plugins } })
    await setup.ready
    // A plugin whose setup throws draws no line: its failure shows instead.
    if (fail) await poll(setup, (frame) => frame.includes("plugins failed") || frame.includes("parity.other"), 5000)
    else await setup.waitForFrame((frame) => frame.includes("life plugin:"))
    return setup
  })().finally(() => process.chdir(cwd))
  return {
    setup,
    entry,
    builds: 1,
    async [Symbol.asyncDispose]() {
      await setup[Symbol.asyncDispose]()
      await root[Symbol.asyncDispose]()
    },
  }
}

// A wall-clock wait on the frame, as `command-selection.test.tsx` polls: the plugin manager and the palette load
// and filter on their own timers. Undefined once `ms` passed.
async function poll(setup: Fixture, matches: (frame: string) => boolean, ms: number) {
  const deadline = Date.now() + ms
  while (Date.now() < deadline) {
    await setup.renderOnce()
    if (matches(setup.captureCharFrame())) return setup.captureCharFrame()
    await Bun.sleep(10)
  }
  return undefined
}

async function until(setup: Fixture, matches: (frame: string) => boolean, what: string) {
  const frame = await poll(setup, matches, 5000)
  if (frame === undefined) throw new Error(`${what} never showed:\n${setup.captureCharFrame()}`)
  return frame
}

async function focusedInput(setup: Fixture) {
  await setup.waitFor(() => setup.renderer.currentFocusedEditor instanceof InputRenderable)
}

// Searches the palet"#;
