//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/oracle/U.2-keymap/harness.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { useKeymap } from "@opentui/keymap/solid"
//   import { resolve } from "../../../../tui/src/config"
//   import { TuiKeybind } from "../../../../tui/src/config/keybind"
//   import { Keymap } from "../../../../tui/src/context/keymap"
//   import { records } from "../../lib/records"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Runs key sequences through the TypeScript TUI's real Keymap.Provider and records the commands they run.
// U.2-keymap.ts runs this with OpenTUI's Solid preload from packages/tui. OpenTUI and Solid resolve as packages/tui
// resolves them, so that this file and the TUI sources share one Solid instance. Writes
// parity/fixtures/U.2/keymap.json.





type Stroke = { name: string; ctrl: boolean; shift: boolean; meta: boolean; super: boolean; hyper: boolean }
type Step = string | number
type Case = { command?: string; keys: Step[]; commands: string[] }
type Scenario = {
  name: string
  keybinds: Record<string, unknown>
  terminalSuspend: boolean
  leaderTimeout?: number
  layout: "isolated" | "all"
  textarea: boolean
  // Names whose sequences the cases press; every name when absent.
  names?: string[]
  extra?: Step[][]
}

const tui = new URL("../../../../tui/", import.meta.url).pathname
const { TextareaRenderable } = await import(Bun.resolveSync("@opentui/core", tui))
const keymapSolid = await import(Bun.resolveSync("@opentui/keymap/solid", tui))
const { testRender } = await import(Bun.resolveSync("@opentui/solid", tui))
const { createComponent, createSignal } = await import(Bun.resolveSync("solid-js", tui))

const names = Object.keys(TuiKeybind.Definitions).filter((name) => name !== "leader")
const escape = "\x1b[27u"
const backspace = "\x1b[127u"

const leaderCases: Step[][] = [
  ["\x18", "n"],
  ["\x18", escape, "n"],
  ["\x18", backspace, "n"],
  ["\x18", backspace, "\x18", "n"],
  ["\x18", "z"],
  ["\x18", "z", "n"],
  ["g", "g"],
  ["g", "x"],
  ["g", escape, "g", "g"],
]

const scenarios: Scenario[] = [
  { name: "defaults isolated", keybinds: {}, terminalSuspend: true, layout: "isolated", textarea: false },
  {
    name: "defaults all",
    keybinds: {},
    terminalSuspend: true,
    layout: "all",
    textarea: false,
    extra: leaderCases,
  },
  {
    name: "defaults all with a focused textarea",
    keybinds: {},
    terminalSuspend: true,
    layout: "all",
    textarea: true,
    extra: [...leaderCases, ["\n"], ["\x1b[57414u"], ["a", "\x1b[13;3u"]],
  },
  ...[false, true].map((textarea) => ({
    name: `value forms${textarea ? " with a focused textarea" : ""}`,
    keybinds: {
      "session.new": "ctrl+n",
      "session.list": ["ctrl+k", "<leader>shift+l"],
      "model.list": { name: "m", ctrl: true, meta: true },
      "agent.list": { key: "alt+a", preventDefault: false },
      "agent.cycle": { key: { name: "tab", ctrl: true } },
      "session.compact": false,
      "session.export": "none",
      "session.timeline": [],
      "help.show": "f1",
      "docs.open": "ctrl+shift+h",
      "theme.switch": "enter",
      "theme.switch_mode": "esc",
      "diff.page.down": "pgdown",
      "diff.page.up": "PGUP",
      "mcp.list": "<leader>esc",
      "variant.list": "zz",
      "session.fork": { key: "ctrl+y", event: "release" },
      "usage.show": ["f5", { key: "f6", fallthrough: true }],
      "input.submit": "ctrl+s",
      "input.newline": "return",
    },
    terminalSuspend: true,
    layout: "all" as const,
    textarea,
    extra: [
      ["\x18", "\x1b[76;2u"],
      ["\x18", escape],
      ["z", "z"],
      ["\x18", "n"],
      ["\x18", "c"],
      ["\x18", "x"],
    ],
  })),
  // The keybinds of the user's cli.json in rs-user-keys, with the legacy Ctrl+\ (0x1c) the encoder skips.
  ...[false, true].map((textarea) => ({
    name: `user cli.json${textarea ? " with a focused textarea" : ""}`,
    keybinds: {
      leader: "ctrl+\\",
      "session.tab.next": "tab",
      "session.tab.previous": "shift+tab",
      "session.tab.close": "ctrl+w",
      "session.new": "ctrl+n",
      "agent.cycle": "none",
      "input.delete.word.backward": "ctrl+backspace,alt+backspace",
    },
    terminalSuspend: true,
    layout: "all" as const,
    textarea,
    extra: [
      ["\x1c", "l"],
      ["\x1c", "m"],
      ["\x1c", "1"],
      ["\x1c", "w"],
      ["\x1c", "n"],
      ["\x1c", escape, "l"],
      ["\x18", "l"],
      ["a", "\x1c", "l"],
      ["\t"],
      ["\x1b[Z"],
      ["\x17"],
      ["\x0e"],
    ],
  })),
  {
    name: "custom leader",
    keybinds: { leader: "alt+x" },
    terminalSuspend: true,
    leaderTimeout: 50,
    layout: "all",
    textarea: false,
    names: ["session.new", "app.exit", "session.list", "session.tab.select.1", "prompt.queue"],
    extra: [
      ["\x1bx", "n"],
      ["\x1bx", 100, "n"],
      ["\x1bx", 10, "n"],
      ["\x18", "n"],
    ],
  },
  {
    name: "leader none",
    keybinds: { leader: "none" },
    terminalSuspend: true,
    layout: "all",
    textarea: false,
    names: ["session.new", "app.exit", "session.list"],
    extra: [
      ["\x18", "n"],
      ["\x18", "q"],
    ],
  },
  {
    name: "no terminal suspend",
    keybinds: {},
    terminalSuspend: false,
    layout: "all",
    textarea: true,
    names: ["terminal.suspend", "input.undo", "input.redo"],
    extra: [["\x1a"], ["\x1b[122;5u"]],
  },
  {
    name: "no terminal suspend with input.undo set",
    keybinds: { "input.undo": "ctrl+y", "terminal.suspend": "ctrl+t" },
    terminalSuspend: false,
    layout: "all",
    textarea: true,
    names: ["terminal.suspend", "input.undo"],
    extra: [["\x1a"], ["\x1b[122;5u"], ["\x1b[121;5u"]],
  },
]

const errors = [
  { nope: "x" },
  { "a.b": "x", "session.new": "ctrl+n", c: "y" },
  { "session.new": 3 },
  { "session.new": [false] },
  { "session.new": { ctrl: true } },
].map((keybinds) => ({ keybinds, error: errorOf(keybinds) }))

const results = []
for (const scenario of scenarios) results.push({ ...scenario, cases: await run(scenario) })

const file = new URL("../../fixtures/U.2/keymap.json", import.meta.url).pathname
await Bun.write(file, records({ scenarios: results, errors }, ["scenarios[].cases[]", "errors[]"]))
console.log(
  `keymap: ${results.reduce((total, scenario) => total + scenario.cases.length, 0)} cases, ${errors.length} errors`,
)
process.exit(0)

async function run(scenario: Scenario): "#;
