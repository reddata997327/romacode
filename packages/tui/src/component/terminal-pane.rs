//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/terminal-pane.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { EmbeddedTerminalRenderable, type RGBA } from "@romatui/core"
//   import { decodePersistentPtyMessage, persistentPtyFrame } from "@romacode/client/solid"
//   import { rgbToOklch, type ResolvedThemeTokens } from "@romacode/theme/tui"
//   import { extend, useRenderer } from "@romatui/solid"
//   import { Option } from "effect"
//   import { createEffect, createSignal, onCleanup, onMount, Show } from "solid-js"
//   import { useClient } from "../context/client"
//   import { Keymap } from "../context/keymap"
//   import { useSessionTerminals } from "../context/session-terminals"
//   import { useTheme, useThemes } from "../context/theme"
//   import { errorMessage } from "../util/error"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn TerminalPane(_props______ptyID__string___resizing___boolean___autoFocus___boolean___onAutoFocus_________void___onFocusRequest____focus_________void____undefined_____void___onDisconnect_________void__: String) {
    // const client = useClient()
    //   const keymap = Keymap.use()
    //   const leader = Keymap.useLeaderActive()
    //   const theme = useTheme()
    //   const themes = useThemes()
    //   const renderer = useRenderer()
    //   const terminals = useSessionTerminals()
    //   const [failure, setFailure] = createSignal<string>()
    //   const attachmentID = crypto.randomUUID()
    //   const stream: StreamItem[] = []
    //   const pendingInput: Uint8Array[] = []
    //   let terminal: EmbeddedTerminalRenderable | undefined
    //   let socket: WebSocket | undefined
    //   let attached = false
    //   let controller = false
    //   let restored = false
    //   let wantsControl = false
    //   let disposed = false
    //   let exited = false
    //   let size: TerminalSize | undefined
    //   let canonicalSize: TerminalSize | undefined
    //   let terminalSize: TerminalSize | undefined
    //   let lastIntermediateRender = 0
    //   let terminalTheme: Uint8Array | undefined
    //   let waitingSize: { size: TerminalSize; resolve: () => void } | undefined
    //
    //   const setCanonicalSize = (value: TerminalSize) => {
    //     canonicalSize = value
    //     if (!terminal) return
    //     terminal.width = value.cols
    //     terminal.height = value.rows
    //   }
    //
    //   const applyTerminalTheme = () => {
    //     if (terminalTheme) terminal?.write(terminalTheme)
    //   }
    //
    //   const send = (data: Uint8Array<ArrayBuffer>) => {
    //     if (attached && socket?.readyState === WebSocket.OPEN) socket.send(data)
    //   }
    //
    //   const interact = () => {
    //     if (!restored) {
    //       wantsControl = true
    //       return
    //     }
    //     if (!size) return
    //     send(persistentPtyFrame(size))
    //   }
    //
    //   createEffect(() => {
    //     if (props.resizing) interact()
    //   })
    //
    //   const sendInput = (data: Uint8Array) => {
    //     if (!restored) {
    //       pendingInput.push(data)
    //       return
    //     }
    //     if (size) send(persistentPtyFrame(size, data))
    // // ... (truncated 221 lines)
}
pub fn terminalPalette(_theme: ResolvedThemeTokens, _mode: String /* "light" | "dark" */, _background: RGBA) {
    // const black = theme.hue.neutral[mode === "dark" ? 800 : 200]
    //   const white = theme.hue.neutral[mode === "dark" ? 200 : 800]
    //   const brightWhite = theme.hue.neutral[mode === "dark" ? 100 : 900]
    //   const blue = terminalHue(theme, rgbToOklch(0, 0, 1).h)
    //   const magenta = terminalHue(theme, rgbToOklch(1, 0, 1).h)
    //   const normal = [
    //     theme.text.feedback.error.base,
    //     theme.text.feedback.success.base,
    //     theme.text.feedback.warning.base,
    //     blue,
    //     magenta,
    //     theme.text.feedback.info.base,
    //     white,
    //   ]
    //   const colors = [
    //     black,
    //     ...normal,
    //     theme.text.muted,
    //     ...normal.slice(0, -1).map((color) => theme.decrease(color)),
    //     brightWhite,
    //   ]
    //   return Buffer.from(
    //     colors
    //       .map((color, index) => `\x1b]4;${index};${hex(color)}\x1b\\`)
    //       .concat(`\x1b]10;${hex(theme.text.base)}\x1b\\`, `\x1b]11;${hex(background)}\x1b\\`)
    //       .join(""),
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"declare module "@romatui/solid" {
  interface RomaTuiComponents {
    embeddedTerminal: typeof EmbeddedTerminalRenderable
  }
}

extend({ embeddedTerminal: EmbeddedTerminalRenderable })

type TerminalSize = { cols: number; rows: number }
type StreamItem =
  | { type: "output"; data: Uint8Array }
  | { type: "resize"; size: TerminalSize; checkpoint?: Uint8Array }
  | { type: "ready" }



function sameSize(first: TerminalSize | undefined, second: TerminalSize | undefined) {
  return !!first && !!second && first.cols === second.cols && first.rows === second.rows
}



function terminalHue(theme: ResolvedThemeTokens, target: number) {
  const nearest = Object.values(theme.hue)
    .map((scale) => {
      const color = scale[400]
      const [red, green, blue, alpha] = color.toInts()
      const converted = rgbToOklch(red / 255, green / 255, blue / 255)
      return { color, alpha, chroma: converted.c, distance: hueDistance(converted.h, target) }
    })
    .filter((item) => item.alpha > 0 && item.chroma >= 0.03)
    .sort((first, second) => first.distance - second.distance)[0]
  if (!nearest || nearest.distance > 30) return theme.hue.accent[400]
  return nearest.color
}

function hueDistance(first: number, second: number) {
  const difference = Math.abs(first - second)
  return Math.min(difference, 360 - difference)
}

function hex(color: RGBA) {
  return `#${color
    .toInts()
    .slice(0, 3)
    .map((value) => value.toString(16).padStart(2, "0"))
    .join("")}`
}"#;
