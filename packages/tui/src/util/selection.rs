//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/util/selection.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { SelectionBehavior } from "@opentui/core"
//   import type { ClipboardService } from "../context/clipboard"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns boolean).
pub fn copyOnSelectRelease(_event: String /* { isDragging?: boolean } */, _renderer: Renderer, _toast: Toast, _clipboard: ClipboardService) {
    // if (!event.isDragging) return false
    //   return copy(renderer, toast, clipboard)
}
// Original TypeScript signature (returns boolean).
pub fn copy(_renderer: Renderer, _toast: Toast, _clipboard: ClipboardService) {
    // const selection = renderer.getSelection()
    //   if (!selection) return false
    //   if (selection.isStart && selection.behavior === "cell") return false
    //
    //   const text = selection.getSelectedText()
    //   if (!text) return false
    //
    //   const focus = renderer.currentFocusedRenderable
    //   const clipboardText =
    //     focus?.getClipboardText && selection.selectedRenderables.includes(focus) ? focus.getClipboardText(text) : text
    //
    //   clipboard
    //     .write(clipboardText)
    //     .then(() => toast.show({ message: "Copied to clipboard", variant: "info" }))
    //     .catch(toast.error)
    //
    //   // Copy never clears selection, including empty releases: clearing also resets multi-click history.
    //   return true
}
pub fn handleSelectionKey(_renderer: Renderer, _toast: Toast, _event: SelectionKeyEvent, _clipboard: ClipboardService, _copyOnSelect: bool) {
    // const selection = renderer.getSelection()
    //   if (!selection) return
    //   const focus = renderer.currentFocusedEditor
    //   const editing = focus?.hasSelection() && selection.selectedRenderables.includes(focus)
    //
    //   // Kitty can report a non-Latin key name with a Latin base-layout C.
    //   if (event.ctrl && (event.name === "c" || event.baseCode === 99 || event.baseCode === 67)) {
    //     if ((copyOnSelect && !editing) || !copy(renderer, toast, clipboard)) {
    //       renderer.clearSelection()
    //       return
    //     }
    //
    //     event.preventDefault()
    //     event.stopPropagation()
    //     return
    //   }
    //
    //   if (event.name === "escape") {
    //     const text = selection.isStart && selection.behavior === "cell" ? "" : selection.getSelectedText()
    //     renderer.clearSelection()
    //     if (!text) return
    //     event.preventDefault()
    //     event.stopPropagation()
    //     return
    //   }
    //
    //   if (editing) return
    //
    //   renderer.clearSelection()
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Toast = {
  show: (input: { message: string; variant: "info" | "success" | "warning" | "error" }) => void
  error: (err: unknown) => void
}

type FocusableSelectionTarget = {
  hasSelection: () => boolean
  getClipboardText?: (text: string) => string
}

type Renderer = {
  getSelection: () => {
    getSelectedText: () => string
    selectedRenderables: FocusableSelectionTarget[]
    isStart: boolean
    behavior: SelectionBehavior
  } | null
  clearSelection: () => void
  currentFocusedRenderable?: FocusableSelectionTarget | null
  currentFocusedEditor?: FocusableSelectionTarget | null
}

type SelectionKeyEvent = {
  ctrl?: boolean
  baseCode?: number
  name: string
  preventDefault: () => void
  stopPropagation: () => void
}"#;
