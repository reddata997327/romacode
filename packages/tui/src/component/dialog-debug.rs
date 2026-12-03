//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/dialog-debug.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createMemo, createSignal, For } from "solid-js"
//   import { Keymap } from "../context/keymap"
//   import { useTheme } from "../context/theme"
//   import { DialogHeader, DialogLayout, useDialog } from "../ui/dialog"
//   import { useRoute } from "../context/route"
//   import { useLocal } from "../context/local"
//   import { useClipboard } from "../context/clipboard"
//   import { useToast } from "../ui/toast"
//   import { describeOS, describeTerminal } from "../util/system"
//   import { useTuiApp } from "../context/runtime"
//   import { useNewDesigns } from "../config"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn DialogDebug() {
    // const theme = useTheme()
    //   const dialog = useDialog()
    //   const route = useRoute()
    //   const local = useLocal()
    //   const clipboard = useClipboard()
    //   const toast = useToast()
    //   const app = useTuiApp()
    //   const newDesigns = useNewDesigns()
    //   const [copied, setCopied] = createSignal(false)
    //
    //   dialog.setSize("large")
    //
    //   const entries = createMemo(() => {
    //     const model = local.model.current()
    //     return [
    //       { label: "Version", value: `${app.version} (${app.channel})` },
    //       { label: "Date", value: new Date().toISOString() },
    //       { label: "OS", value: describeOS() },
    //       { label: "Terminal", value: describeTerminal() },
    //       { label: "Session ID", value: route.data.type === "session" ? route.data.sessionID : "n/a" },
    //       { label: "Model", value: model ? `${model.providerID}/${model.modelID}` : "n/a" },
    //     ]
    //   })
    //
    //   const copy = () => {
    //     const text = entries()
    //       .map((entry) => `${entry.label}: ${entry.value}`)
    //       .join("\n")
    //     void clipboard
    //       .write(text)
    //       .then(() => {
    //         setCopied(true)
    //         toast.show({ message: "Debug info copied to clipboard", variant: "info" })
    //       })
    //       .catch(toast.error)
    //   }
    //
    //   Keymap.createLayer(() => ({
    //     mode: "modal",
    //     commands: [{ bind: newDesigns() ? "c" : "return", title: "Copy debug info", group: "Dialog", run: copy }],
    //   }))
    //
    //   const copyAction = () => ({
    //     title: copied() ? "✓ copied" : "copy",
    //     key: newDesigns() ? "c" : "enter",
    //     color: copied() ? theme.text.feedback.success.base : undefined,
    //     onTrigger: copy,
    //   })
    //
    //   return (
    //     <DialogLayout
    //       header={<DialogHeader title="Debug" description="Share this when reporting an issue" />}
    //       footer={{
    //         actions: { primary: [copyAction()] },
    //         get children() {
    //           if (newDesigns()) return undefined
    //           return <text fg={theme.text.muted}>Share this when reporting an issue.</text>
    //         },
    //       }}
    //     >
    // // ... (truncated 16 lines)
}
