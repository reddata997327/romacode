//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/error-component.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { TextAttributes, type ScrollBoxRenderable } from "@opentui/core"
//   import { useKeyboard, useTerminalDimensions } from "@opentui/solid"
//   import { createSignal, For, Show } from "solid-js"
//   import { getScrollAcceleration } from "../util/scroll"
//   import { useClipboard } from "../context/clipboard"
//   import { useExit } from "../context/exit"
//   import { useTuiApp } from "../context/runtime"
//   import { describeOS, describeTerminal } from "../util/system"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn ErrorComponent(_props: String /* { error: Error; reset: () => void; mode?: "dark" | "light" } */) {
    // const term = useTerminalDimensions()
    //   const exit = useExit()
    //   const clipboard = useClipboard()
    //   const app = useTuiApp()
    //   const [copyState, setCopyState] = createSignal<"idle" | "copied" | "failed">("idle")
    //
    //   // Safe fallback palette per mode (mirrors theme/assets/romacode.json) since the
    //   // theme context may be the thing that crashed.
    //   const isLight = props.mode === "light"
    //   const colors = isLight
    //     ? {
    //         bg: "#ffffff",
    //         element: "#f5f5f5",
    //         borderSubtle: "#d4d4d4",
    //         text: "#1a1a1a",
    //         muted: "#8a8a8a",
    //         primary: "#3b7dd8",
    //         onPrimary: "#ffffff",
    //         error: "#d1383d",
    //         success: "#3d9a57",
    //       }
    //     : {
    //         bg: "#0a0a0a",
    //         element: "#1e1e1e",
    //         borderSubtle: "#3c3c3c",
    //         text: "#eeeeee",
    //         muted: "#808080",
    //         primary: "#fab283",
    //         onPrimary: "#0a0a0a",
    //         error: "#e06c75",
    //         success: "#7fd88f",
    //       }
    //
    //   const message = props.error.message || "An unknown error occurred."
    //   const stack = props.error.stack || "No stack trace available."
    //   const issueURL = buildIssueURL(message, stack, app.version)
    //
    //   const copyReport = () => {
    //     void clipboard
    //       .write(issueURL.toString())
    //       .then(() => setCopyState("copied"))
    //       .catch(() => setCopyState("failed"))
    //   }
    //
    //   const actions = [
    //     {
    //       key: "c",
    //       label: () => ({ idle: "Copy report", copied: "✓ Copied", failed: "Copy failed" })[copyState()],
    //       copy: true,
    //       onUse: copyReport,
    //     },
    //     { key: "r", label: () => "Restart", onUse: props.reset },
    //     { key: "q", label: () => "Quit", onUse: () => exit() },
    //   ]
    //   const [selected, setSelected] = createSignal(0)
    //   const move = (delta: number) => setSelected((prev) => (prev + delta + actions.length) % actions.length)
    //   let scroll: ScrollBoxRenderable | undefined
    //
    //   useKeyboard((evt) => {
    //     if (evt.ctrl && evt.name === "c") return exit()
    // // ... (truncated 148 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function buildIssueURL(message: string, stack: string, version: string) {
  // Field keys match the ids in .github/ISSUE_TEMPLATE/bug-report.yml so the issue
  // form opens pre-filled. Populating os/terminal/reproduce keeps the report past
  // the contributing-guidelines compliance check, which pushes for system info.
  const url = new URL("https://github.com/reddata997327/romacode/issues/new?template=bug-report.yml")
  url.searchParams.set("title", `TUI crash: ${message}`)
  url.searchParams.set("romacode-version", version)
  url.searchParams.set("os", describeOS())
  url.searchParams.set("terminal", describeTerminal())
  url.searchParams.set(
    "reproduce",
    "Reported automatically from the Romacode crash screen. If you can, describe what you were doing when it crashed.",
  )

  // Budget the stack against the fully URL-encoded length (not the raw length) so
  // the final link stays under GitHub's practical limit; flag truncation so a
  // clipped trace is obvious. searchParams.set handles encoding without throwing,
  // so measuring url.toString() is both correct and safe on any input.
  const MAX_URL_LENGTH = 6000
  const marker = "\n… (truncated)"
  const head = `The Romacode TUI crashed with an unexpected error.\n\n**Error:** ${message}\n\n**Stack trace:**\n`
  const setBody = (body: string) => url.searchParams.set("description", head + "```\n" + body + "\n```")

  setBody(stack)
  if (url.toString().length <= MAX_URL_LENGTH) return url

  // Largest raw stack prefix whose encoded URL (with the marker) still fits.
  let lo = 0
  let hi = stack.length
  while (lo < hi) {
    const mid = Math.ceil((lo + hi) / 2)
    setBody(stack.slice(0, mid) + marker)
    if (url.toString().length <= MAX_URL_LENGTH) lo = mid
    else hi = mid - 1
  }
  setBody(stack.slice(0, lo) + marker)
  return url
}"#;
