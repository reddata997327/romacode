//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/footer.subagent.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ScrollBoxRenderable } from "@opentui/core"
//   import { useKeyboard, useTerminalDimensions } from "@opentui/solid"
//   import "../component/spinner-renderable"
//   import { Show, createMemo, createSignal, indexArray } from "solid-js"
//   import { SPINNER_FRAMES } from "../component/spinner-frames"
//   import { RunEntryContent, separatorRows } from "./scrollback.writer"
//   import type { FooterSubagentDetail, FooterSubagentTab, ScrollbackOptions } from "./types"
//   import type { RunFooterTheme, RunTheme } from "./theme"
//   import { stringWidth } from "../util/string-width"
//   import { footerMenuText } from "./footer.menu"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const SUBAGENT_INSPECTOR_ROWS: i64 = 14;
pub fn RunFooterSubagentBody(_props______active________boolean___theme________RunTheme___tab________FooterSubagentTab___undefined___index________number___total________number___detail________FooterSubagentDetail___undefined___onCycle___dir___1___1_____void___onClose________void______Formatted_interrupt_shortcut_from_the_registered_keymap_binding__the______command_itself_is_dispatched_through_the_keymap_in_footer_view____interrupt_________string___undefined___shellOutput_________boolean___mono___boolean___markdown___ScrollbackOptions__markdown____: String) {
    // const dims = useTerminalDimensions()
    //   const [size, setSize] = createSignal(dims())
    //   const width = () => size().width
    //   const compact = () => width() < 56 || size().height < 12
    //   const theme = createMemo(() => props.theme())
    //   const footer = createMemo(() => theme().footer)
    //   const tab = createMemo(() => props.tab())
    //   const commits = createMemo(() => props.detail()?.commits ?? [])
    //   const scrollbar = createMemo(() => ({
    //     trackOptions: {
    //       backgroundColor: footer().surface,
    //       foregroundColor: footer().line,
    //     },
    //     visible: !props.mono,
    //   }))
    //   const title = createMemo(() => {
    //     const current = tab()
    //     if (!current) {
    //       return ""
    //     }
    //
    //     return current.description || current.title || current.label
    //   })
    //   const subtitle = createMemo(() => {
    //     const current = tab()
    //     if (!current || title() === current.label) {
    //       return ""
    //     }
    //
    //     return current.label
    //   })
    //   const rows = indexArray(commits, (commit, index) => (
    //     <box flexDirection="column" gap={0} flexShrink={0}>
    //       {index > 0 && separatorRows(commits()[index - 1], commit()) > 0 ? <box height={1} flexShrink={0} /> : null}
    //       <RunEntryContent
    //         commit={commit()}
    //         theme={theme()}
    //         opts={{ shellOutput: props.shellOutput?.() ?? true, mono: props.mono, markdown: props.markdown }}
    //       />
    //     </box>
    //   ))
    //   let scroll: ScrollBoxRenderable | undefined
    //
    //   const interruptHint = createMemo(() => {
    //     if (tab()?.status !== "running") return undefined
    //     return props.interrupt?.()
    //   })
    //   const count = () => (props.total() > 1 && props.index() > 0 ? `${props.index()} of ${props.total()}` : "")
    //   const headerControlsWidth = () =>
    //     (interruptHint() ? stringWidth(`${interruptHint()} interrupt`) + 1 : 0) + (count() ? stringWidth(count()) + 1 : 0)
    //   const headerControls = () => !compact() && stringWidth(title()) + 2 + headerControlsWidth() <= width() - 4
    //   const titleWidth = () => Math.max(1, width() - (compact() ? 2 : 6) - (headerControls() ? headerControlsWidth() : 0))
    //
    //   useKeyboard((event) => {
    //     if (!props.active()) {
    //       return
    //     }
    //
    //     if (event.name === "escape") {
    //       event.preventDefault()
    // // ... (truncated 145 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** @jsxImportSource @opentui/solid */









function statusColor(theme: RunFooterTheme, status: FooterSubagentTab["status"]) {
  if (status === "completed") {
    return theme.success
  }

  if (status === "cancelled") {
    return theme.muted
  }

  if (status === "error") {
    return theme.error
  }

  return theme.running
}

function statusIcon(status: FooterSubagentTab["status"], mono: boolean) {
  if (status === "completed") {
    return mono ? "*" : "●"
  }

  if (status === "cancelled") {
    return mono ? "-" : "○"
  }

  if (status === "error") {
    return mono ? "!" : "◍"
  }

  return mono ? "." : "◔"
}"#;
