//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/routes/session/composer/terminals-tab.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createEffect, createMemo, createSignal, For, onCleanup, onMount, Show } from "solid-js"
//   import { TextAttributes } from "@romatui/core"
//   import { Keymap } from "../../../context/keymap"
//   import { useSessionTerminals } from "../../../context/session-terminals"
//   import { useTheme } from "../../../context/theme"
//   import { useToast } from "../../../ui/toast"
//   import { useComposerTab } from "./context"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn TerminalsTab(_props: String /* { sessionID: string; visibleTerminalID?: string } */) {
    // const composer = useComposerTab()
    //   const terminals = useSessionTerminals()
    //   const theme = useTheme()
    //   const toast = useToast()
    //   const failure = () => toast.show({ variant: "error", message: "Unable to load terminal" })
    //   const [selected, setSelected] = createSignal<number>()
    //   const session = () => terminals.get(props.sessionID)
    //   const entries = () => session()?.terminals ?? []
    //
    //   onMount(() => {
    //     const cleanup = composer.register({ id: "terminals", label: "Terminals" })
    //     onCleanup(cleanup)
    //   })
    //
    //   createEffect(() => {
    //     if (!composer.active("terminals")) return
    //     const index = entries().findIndex((terminal) => terminal.id === props.visibleTerminalID)
    //     setSelected(index < 0 ? undefined : index)
    //   })
    //
    //   const select = () => {
    //     const index = selected()
    //     if (index === undefined) return
    //     const terminal = entries()[index]
    //     composer.close()
    //     if (terminal) {
    //       void terminals.selectTerminal(props.sessionID, terminal.id).catch(failure)
    //       return
    //     }
    //     void terminals.newTerminal(props.sessionID).catch(failure)
    //   }
    //
    //   Keymap.createLayer(() => ({
    //     mode: "composer",
    //     enabled: () => composer.active("terminals"),
    //     priority: 1,
    //     commands: [
    //       {
    //         id: "composer.terminal.up",
    //         title: "Previous terminal",
    //         group: "Composer",
    //         run: () => setSelected((index) => ((index ?? 0) + entries().length) % (entries().length + 1)),
    //       },
    //       {
    //         id: "composer.terminal.down",
    //         title: "Next terminal",
    //         group: "Composer",
    //         run: () => setSelected((index) => ((index ?? -1) + 1) % (entries().length + 1)),
    //       },
    //       {
    //         id: "composer.terminal.select",
    //         title: "Select terminal",
    //         group: "Composer",
    //         run: select,
    //       },
    //     ],
    //   }))
    //
    //   return (
    //     <Show when={composer.active("terminals")}>
    // // ... (truncated 44 lines)
}
