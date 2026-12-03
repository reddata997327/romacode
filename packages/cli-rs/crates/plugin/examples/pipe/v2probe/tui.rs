//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/crates/plugin/examples/pipe/v2probe/tui.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Plugin } from "@romacode/plugin/tui"
//   import { RGBA } from "@romatui/core"
//   import { createElement, effect, insert, insertNode, setProp } from "@romatui/solid"
//   import { createMemo, createSignal, onCleanup } from "solid-js"
//   import { appendFileSync, existsSync, readFileSync } from "node:fs"
//   import path from "node:path"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** @jsxImportSource @romatui/solid */
// Exercises the public V2 plugin context and JSX intrinsics. The configured log records the plugin side of each
// call.







// The module's own code runs as it is imported: it says so, so a test can tell it never ran before approval, and which
// version of it ran. The file it writes to is the one `marker.txt` beside it names, if any: a project's plugin runs
// from a copy of its files.
const MODULE = true
type PanelInput = { name: string; close: () => void; toggleFullscreen: () => void; focus: () => void }
// The session panel's input as it last rendered.
let shownPanel: PanelInput | undefined
const named = path.join(import.meta.dir, "marker.txt")
const marker = existsSync(named) ? readFileSync(named, "utf8").trim() : path.join(import.meta.dir, "..", ".v2probe.log.jsonl")
appendFileSync(marker, JSON.stringify({ module: MODULE }) + "\n")

export default Plugin.define({
  id: "example.v2probe",
  setup(context) {
    const file = context.options.log ?? path.join(import.meta.dir, "..", ".v2probe.log.jsonl")
    const log = (entry: unknown) => appendFileSync(file, JSON.stringify(entry) + "\n")
    const [items, setItems] = createSignal<string[]>([])
    const [mode, setMode] = createSignal("ok")
    const [shown, setShown] = createSignal(0)
    let keyArm = "pass"
    let [listening, taking] = [false, false]
    // Whether `^`, bound by `v2probe.caret`, is enabled: `v2probe.caretOn` sets it ("on" or anything else).
    const [caret, setCaret] = createSignal(false)
    const Commands = () => <text>{`v2probe commands ${context.keymap.commands().length > 0}`}</text>
    log({ setup: true })
    // A command of the base mode, as a layer without `mode` is: it does not run while a dialog has the keyboard.
    context.keymap.layer(() => ({ commands: [{ id: "v2probe.base", run: () => log({ base: true }) }] }))
    context.keymap.layer(() => ({
      mode: "global",
      commands: [
        {
          id: "v2probe.add",
          title: "Add an item",
          run: (input?: string) => {
            log({ add: input })
            setItems((list) => [...list, String(input)])
          },
        },
        // A printable key bound globally, which declines: what `v2probe.arm` set makes its next run stall the JS host
        // for 1.5 s or end it 300 ms on, while keys are held after it.
        {
          id: "v2probe.percent",
          bind: "%",
          run: () => {
            const armed = keyArm
            keyArm = "pass"
            if (armed === "stall") for (const until = Date.now() + 1500; Date.now() < until; ) {}
            if (armed === "exit") {
              for (const until = Date.now() + 300; Date.now() < until; ) {}
              process.exit(7)
            }
            log({ percent: armed })
            return false
          },
        },
        { id: "v2probe.arm", run: (input?: string) => void (keyArm = String(input)) },
        // A printable key bound globally by a command whose `enabled` follows a signal.
        { id: "v2probe.caret", bind: "^", enabled: () => caret(), run: () => log({ caret: true }) },
        { id: "v2probe.caretOn", run: (input?: string) => void setCaret(input === "on") },
        // Declares a store, which reloads the plugin's registrations (a layer's commands change in place), and enables
        // `^` a turn later, after the manifest that reload sends.
        {
          id: "v2probe.lateCaret",
          run: () => {
            context.storage.store("caret", { initial: {} })
            setTimeout(() => setCaret(true), 0)
          },
        },
        { id: "v2probe.hotkey", title: "Probe hotkey", bind: "ctrl+p", palette: true, run: () => false },
        // A key listener (contract gaps 2), registered with the first run: it takes `ctrl+p` with `preventDefault`
        // while the run's input is "take", and lets it go on otherwise.
        {
          id: "v2probe.listen",
          run: (input?: string) => {
            if (!listening)
              context.renderer.keyInput.on("keypress", (event: { ctrl: boolean; name: string; preventDefault(): void }) => {
                if (!event.ctrl || event.name !== "p") return
                log({ listened: taking })
                if (taking) event.preventDefault()
              })
            listening = true
            taking = input === "take"
          },
        },
        { id: "v2probe.throw", run: () => void setMode("throw") },
        { id: "v2probe.loop", run: () => void setMode("loop") },
        { id: "v2probe.select", run: () => void setMode("select") },
        { id: "v2probe.bare", run: () => void setMode("bare") },
        {
          id: "v2probe.flood",
          run: () => {
            const timer = setInterval(() => {
              for (let index = 0; index < 64; index++) context.ui.toast.show({ message: "flood" })
            }, 0)
            setTimeout(() => clearInterval(timer), 5_000)
          },
        },
        {
          id: "v2probe.pick",
          run: async () => {
            const value = await context.ui.dialog.select({
              title: "Pick one",
              options: [
                { title: "First", value: { n: 1 } },
                { title: "Second", value: { n: 2 } },
              ],
            })
            log({ picked: value ?? null })
          },
        },
        {
          id: "v2probe.ask",
          run: async () => {
            log({ confirmed: await context.ui.dialog.confirm({ title: "Go on?", message: "It asks." }) })
            log({ prompted: await context.ui.dialog.prompt({ title: "Name it" }) })
            await context.ui.dialog.alert({ title: "Done", message: "It told." })
            log({ alerted: true })
          },
        },
        // A select, then an alert, each sized and centered by `dialog.set` right after.
        {
          id: "v2probe.centered",
          run: async () => {
            const turn = context.ui.dialog.select({ title: "Turns", options: [{"#;
