//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/routes/session/composer/scripts-tab.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createMemo, createSignal, For, Show, createEffect, on, onCleanup } from "solid-js"
//   import { createStore } from "solid-js/store"
//   import { TextAttributes, ScrollBoxRenderable } from "@opentui/core"
//   import { useData } from "../../../context/data"
//   import { useClient } from "../../../context/client"
//   import { useTheme } from "../../../context/theme"
//   import { Keymap } from "../../../context/keymap"
//   import { Locale } from "../../../util/locale"
//   import { scriptLabel } from "../../../util/session"
//   import { useComposerTab } from "./context"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn ScriptsTab(_props: String /* { sessionID: string } */) {
    // const data = useData()
    //   const client = useClient()
    //   const theme = useTheme()
    //   const composer = useComposerTab()
    //   const shortcuts = Keymap.useShortcuts()
    //
    //   // Scripts show for the main session only, like desktop.
    //   const runningScripts = createMemo(() =>
    //     data.session.get(props.sessionID)?.parentID
    //       ? []
    //       : data.job.list(props.sessionID).filter((job) => job.kind === "codemode" && job.sessionID === props.sessionID),
    //   )
    //   // Labels scan the transcript, so only while the tab shows.
    //   const entries = createMemo(() => {
    //     if (!composer.active("scripts")) return []
    //     const messages = data.session.message.list(props.sessionID)
    //     return runningScripts().map((job) => ({
    //       id: job.id,
    //       label: scriptLabel(messages, job),
    //       started: job.time.started,
    //     }))
    //   })
    //
    //   const [store, setStore] = createStore({ selected: 0 })
    //   const [now, setNow] = createSignal(Date.now())
    //   let scroll: ScrollBoxRenderable | undefined
    //
    //   createEffect(() => {
    //     const count = runningScripts().length
    //     if (store.selected >= count) setStore("selected", Math.max(0, count - 1))
    //   })
    //
    //   createEffect(() => {
    //     if (!composer.active("scripts")) return
    //     setNow(Date.now())
    //     const timer = setInterval(() => setNow(Date.now()), 1_000)
    //     onCleanup(() => clearInterval(timer))
    //   })
    //
    //   createEffect(() => {
    //     if (!scroll || scroll.isDestroyed) return
    //     const target = scroll.getChildren()[store.selected]
    //     if (!target) return
    //     const y = target.y - scroll.y
    //     if (y >= scroll.height || y < 0) {
    //       const center = Math.floor(scroll.height / 2)
    //       scroll.scrollBy(y - center)
    //     }
    //   })
    //
    //   createEffect(
    //     on(
    //       () => runningScripts().length > 0,
    //       (running) => {
    //         if (!running) return
    //         onCleanup(
    //           composer.register({
    //             id: "scripts",
    //             label: "Scripts",
    //             hints: () =>
    // // ... (truncated 93 lines)
}
