//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/session-frame.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import { useRenderer, useTerminalDimensions } from "@romatui/solid"
//   import { batch, createEffect, createMemo, createResource, createSignal, on, onCleanup, Show } from "solid-js"
//   import { useConfig } from "../config"
//   import { useData } from "../context/data"
//   import { Keymap } from "../context/keymap"
//   import { InteractivityProvider } from "../context/interactivity"
//   import { useSessionTerminals } from "../context/session-terminals"
//   import { usePromptRef } from "../context/prompt"
//   import { usePanel } from "../context/panel"
//   import { useStorage } from "../context/storage"
//   import { useDialog } from "../ui/dialog"
//   import { Session } from "../routes/session"
//   import { Sidebar } from "../routes/session/sidebar"
//   import { clampSessionPaneWidth, SESSION_SIDEBAR_WIDTH } from "../ui/layout"
//   import { createPaneResize } from "../ui/pane-resize"
//   import { PaneResizeHandle } from "../ui/pane-resize-handle"
//   import { useToast } from "../ui/toast"
//   import { TerminalPane } from "./terminal-pane"
//   import { PanelHost } from "./panel-host"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn SessionFrame(_props: String /* { sessionID: string; verticalTabsWidth: number } */) {
    // const sessions = useSessionTerminals()
    //   const prompt = usePromptRef()
    //   const config = useConfig()
    //   const data = useData()
    //   const toast = useToast()
    //   const terminalError = () => toast.show({ variant: "error", message: "Unable to load terminal" })
    //   const renderer = useRenderer()
    //   const dimensions = useTerminalDimensions()
    //   const panels = usePanel()
    //   const dialog = useDialog()
    //   const availableWidth = () => Math.max(0, dimensions().width - props.verticalTabsWidth)
    //   const defaultPaneWidth = () => Math.max(1, Math.floor(panels.width() / 2))
    //   const [layout, updateLayout] = useStorage().store<{ paneWidth?: number; terminalWidth?: number }>("layout", {
    //     initial: {},
    //   })
    //   const paneResize = createPaneResize({
    //     value: () => layout.paneWidth ?? layout.terminalWidth ?? defaultPaneWidth(),
    //     defaultValue: defaultPaneWidth,
    //     clamp: (width) => clampSessionPaneWidth(width, panels.width()),
    //     fromMouse: (event) => dimensions().width - event.x - 1,
    //     contains: (event, width) => event.x >= dimensions().width - width - 1 && event.x <= dimensions().width - width,
    //     onCommit: (width) => {
    //       void updateLayout((draft) => {
    //         draft.paneWidth = width
    //       }).catch((error) => console.error("Failed to persist TUI layout", error))
    //     },
    //   })
    //   let resizeRelease = false
    //   const finishPaneResize = (event: MouseEvent) => {
    //     if (paneResize.resizing()) {
    //       // A captured drag-end can be followed by mouse-up on the focus overlay.
    //       resizeRelease = true
    //       queueMicrotask(() => {
    //         resizeRelease = false
    //       })
    //     }
    //     paneResize.onMouseUp(event)
    //   }
    //   const [sidebarOpen, setSidebarOpen] = createSignal(false)
    //   const [sessionWidth, setSessionWidth] = createSignal<number>()
    //   const [activePane, setActivePane] = createSignal<"session" | "right">("session")
    //   const [restoreTerminalFocus, setRestoreTerminalFocus] = createSignal(false)
    //   let focusTerminal: (() => void) | undefined
    //   let showTerminals: (() => void) | undefined
    //   let sessionScroll: ScrollBoxRenderable | undefined
    //   let sessionNode: BoxRenderable | undefined
    //   let rightNode: BoxRenderable | undefined
    //   let panelNode: BoxRenderable | undefined
    //   createResource(
    //     () => (sessions.available() ? props.sessionID : undefined),
    //     (sessionID) => sessions.refresh(sessionID).catch(() => undefined),
    //   )
    //   const session = () => sessions.get(props.sessionID)
    //   const selectedTerminal = () => {
    //     if (!sessions.available()) return
    //     const value = session()
    //     return value.terminals.find((terminal) => terminal.id === value.selectedTerminalID)
    //   }
    //   const activePanel = createMemo(() => {
    //     const current = panels.current()
    // // ... (truncated 310 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function within(node: Renderable | null | undefined, root: Renderable | undefined) {
  if (!root) return false
  for (let current = node; current; current = current.parent) {
    if (current === root) return true
  }
  return false
}"#;
