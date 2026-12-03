//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/feature-plugins/prompt/btw.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Plugin } from "@romacode/plugin/tui"
//   import { TextAttributes, type ScrollBoxRenderable } from "@romatui/core"
//   import { useKeyboard, useTerminalDimensions } from "@romatui/solid"
//   import { createMemo, createSignal, Show } from "solid-js"
//   import { Spinner } from "../../component/spinner"
//   import { useConfig } from "../../config"
//   import { useClipboard } from "../../context/clipboard"
//   import { Keymap } from "../../context/keymap"
//   import { useTheme, useThemes } from "../../context/theme"
//   import { usePlugin } from "../../plugin/context"
//   import { DIALOG_INSET, DialogBleed, DialogFooter, DialogHeader, DialogLayout } from "../../ui/dialog"
//   import { useSessionLinks } from "../../ui/session-link"
//   import { useToast } from "../../ui/toast"
//   import { getScrollAcceleration } from "../../util/scroll"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn Answer(_props______question__string___answer__string___markdown__ReturnType_typeof_usePlugin___markdown____: String) {
    // const toast = useToast()
    //   const clipboard = useClipboard()
    //   const theme = useTheme().surface("dialog")
    //   const overlay = useTheme()
    //   const syntax = useThemes().currentSyntax
    //   const config = useConfig().data
    //   const dimensions = useTerminalDimensions()
    //   const maxHeight = createMemo(() => Math.max(8, Math.floor(dimensions().height * 0.6)))
    //   const [copied, setCopied] = createSignal(false)
    //   let scroll: ScrollBoxRenderable | undefined
    //
    //   const copy = () => {
    //     void clipboard
    //       .write(props.answer)
    //       .then(() => setCopied(true))
    //       .catch(toast.error)
    //   }
    //
    //   Keymap.createLayer(() => ({
    //     mode: "modal",
    //     commands: [{ bind: "c", title: "Copy answer", group: "Dialog", run: copy }],
    //   }))
    //
    //   useKeyboard((event) => {
    //     if (!scroll) return
    //     if (event.name === "up" || event.name === "k") return scroll.scrollBy(-1)
    //     if (event.name === "down" || event.name === "j") return scroll.scrollBy(1)
    //     if (event.name === "pageup") return scroll.scrollBy(-maxHeight())
    //     if (event.name === "pagedown") return scroll.scrollBy(maxHeight())
    //     if (event.name === "home") return scroll.scrollTo(0)
    //     if (event.name === "end") return scroll.scrollTo(scroll.scrollHeight)
    //   })
    //
    //   return (
    //     <DialogLayout
    //       header={
    //         <DialogHeader
    //           gap={2}
    //           titleView={
    //             <text attributes={TextAttributes.BOLD} fg={theme.text.base} flexShrink={0}>
    //               /btw
    //             </text>
    //           }
    //         >
    //           <text fg={theme.text.muted} wrapMode="none" flexGrow={1} truncate>
    //             {props.question.replace(/\s+/g, " ")}
    //           </text>
    //         </DialogHeader>
    //       }
    //       footer={{
    //         actions: {
    //           primary: [
    //             copied()
    //               ? { title: "✓ copied", color: theme.text.feedback.success.base, onTrigger: copy }
    //               : { title: "copy response", key: "c", onTrigger: copy },
    //           ],
    //         },
    //       }}
    //       legacyFooter={
    //         <DialogFooter
    // // ... (truncated 36 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// session.generate exposes the session's tools but runs no tool loop, so a
// tool call would surface as an empty answer.
const instructions = [
  "The user is asking a quick side question about the conversation so far.",
  "Answer directly and concisely in markdown from what you already know.",
  "Do not call any tools and do not take any actions.",
].join(" ")

export default Plugin.define({
  id: "romacode.btw",
  setup(context) {
    const [pending, setPending] = createSignal(0)

    context.ui.slot({
      append: "prompt.footer.status",
      render: () => {
        const theme = useTheme()
        return (
          <Show when={pending() > 0}>
            <box flexShrink={0}>
              <Spinner color={theme.hue.interactive[200]}>/btw</Spinner>
            </box>
          </Show>
        )
      },
    })

    context.ui.slot({
      append: "app",
      render() {
        const toast = useToast()
        // Dialogs render beside PluginProvider, so Answer cannot call usePlugin().
        const plugins = usePlugin()
        context.keymap.layer(() => ({
          mode: "global",
          commands: [
            {
              id: "session.aside",
              title: "Ask a side question",
              description: "One-shot answer from the session's context without adding to the conversation",
              group: "Session",
              palette: true,
              slash: { name: "btw", arguments: true },
              async run(input) {
                const route = context.ui.router.current()
                if (route.type !== "session") {
                  toast.show({ message: "Open a session first", variant: "warning" })
                  return
                }
                const question =
                  input?.trim() || (await context.ui.dialog.prompt({ title: "/btw", placeholder: "Ask anything" }))
                if (!question) return
                setPending((count) => count + 1)
                await context.client.session
                  .generate({ sessionID: route.sessionID, prompt: [instructions, question].join("\n\n") })
                  .then((result) => {
                    context.ui.dialog.show(() => (
                      <Answer question={question} answer={result.text.trim()} markdown={plugins.markdown} />
                    ))
                    context.ui.dialog.set({ size: "large", centered: true })
                  })
                  .catch((cause: unknown) => toast.error(cause))
                  .finally(() => setPending((count) => count - 1))
              },
            },
          ],
        }))
        return null
      },
    })
  },
})"#;
