//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/dialog-open.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { batch, createEffect, createMemo, createResource, createSignal, onCleanup, Show } from "solid-js"
//   import type { RomacodeEvent, SessionInfo } from "@romacode/client"
//   import path from "path"
//   import { useTerminalDimensions } from "@romatui/solid"
//   import { DIALOG_LIST_INSET, dialogWidth, useDialog } from "../ui/dialog"
//   import { DialogSelect, dialogSelectContentWidth, type DialogSelectRef } from "../ui/dialog-select"
//   import { DialogPrompt } from "../ui/dialog-prompt"
//   import { useRoute } from "../context/route"
//   import { useData } from "../context/data"
//   import { useClient } from "../context/client"
//   import { useLocation } from "../context/location"
//   import { useSessionTabs } from "../context/session-tabs"
//   import { useTheme } from "../context/theme"
//   import { Keymap } from "../context/keymap"
//   import { Locale } from "../util/locale"
//   import { abbreviateHome } from "../runtime"
//   import { useTuiPaths } from "../context/runtime"
//   import { truncateFilePath } from "../ui/file-path"
//   import { useToast } from "../ui/toast"
//   import { errorMessage } from "../util/error"
//   import { stringWidth } from "../util/string-width"
//   import { parseSessionID } from "@romacode/util/session-mention"
//   import { withTimestampedFallback } from "@romacode/util/session-title-fallback"
//   import { sessionStatusGutter } from "./dialog-session-list"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DialogOpenKey_SOURCE: &str = r#"Symbol("DialogOpen")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn DialogOpen(_props: String /* { sessions: SessionInfo[]; onLoad: (sessions: SessionInfo[]) => void } */) {
    // const dialog = useDialog()
    //   const route = useRoute()
    //   const data = useData()
    //   const client = useClient()
    //   const location = useLocation()
    //   const sessionTabs = useSessionTabs()
    //   const toast = useToast()
    //   const theme = useTheme().surface("dialog")
    //   const paths = useTuiPaths()
    //   const dimensions = useTerminalDimensions()
    //   const shortcuts = Keymap.useShortcuts()
    //   const [filter, setFilter] = createSignal("")
    //   const [selectionMoved, setSelectionMoved] = createSignal(false)
    //   let closed = false
    //   onCleanup(() => {
    //     closed = true
    //   })
    //   const [recent] = createResource(() => {
    //     // A late read must not overwrite deletion or placement facts observed in flight.
    //     const changed = new Map<string, Extract<RomacodeEvent, { type: "session.deleted" | "session.moved" }>>()
    //     const unsubscribe = client.event.listen((message) => {
    //       const event = message.details
    //       if (event.type === "session.deleted" || event.type === "session.moved") changed.set(event.data.sessionID, event)
    //     })
    //     onCleanup(unsubscribe)
    //     return client.api.session
    //       .list({ limit: 50, order: "desc", parentID: null, archived: false })
    //       .then((response) => {
    //         if (!closed)
    //           props.onLoad(
    //             response.data.flatMap((session) => {
    //               const event = changed.get(session.id)
    //               if (!event) return [session]
    //               if (event.type === "session.deleted") return []
    //               return [moveOpenSession(props.sessions.find((entry) => entry.id === session.id) ?? session, event)]
    //             }),
    //           )
    //         return true
    //       })
    //       .catch(() => false)
    //       .finally(unsubscribe)
    //   })
    //   const [projects] = createResource(() =>
    //     data.project.sync().then(
    //       () => true,
    //       () => false,
    //     ),
    //   )
    //   const [view, setView] = createSignal<OpenView>({ type: "projects" })
    //   const projectID = () => {
    //     const current = view()
    //     return current.type === "worktrees" ? current.projectID : undefined
    //   }
    //   const [focus, setFocus] = createSignal<OpenTarget>()
    //   const [creation, setCreation] = createSignal<OpenSelection>()
    //   const [creating, setCreating] = createSignal(false)
    //   let projectsSelection: OpenSelection | undefined
    //   let select: DialogSelectRef<OpenTarget> | undefined
    //   let pending: OpenSelection | undefined
    //   function snapshot(): OpenSelection {
    // // ... (truncated 384 lines)
}
pub fn moveOpenSession(_session: SessionInfo, _event: String /* Extract<RomacodeEvent */, ___type___session_moved____: String) {
    // return {
    //     ...session,
    //     location: event.data.location,
    //     projectID: event.data.projectID ?? session.projectID,
    //     subpath: event.data.subpath,
    //     time: { ...session.time, updated: Math.max(session.time.updated, event.created) },
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const RECENT_LIMIT = 8
type OpenTarget =
  | { type: "session"; sessionID: string }
  | { type: "project"; directory: string; projectID?: string }

type OpenView = { type: "projects" } | { type: "worktrees"; projectID: string }

type OpenSelection = { view: OpenView; filter: string; selected?: OpenTarget }





function timeAgo(timestamp: number) {
  const minutes = Math.floor((Date.now() - timestamp) / 60_000)
  if (minutes < 1) return "now"
  if (minutes < 60) return `${minutes}m`
  const hours = Math.floor(minutes / 60)
  if (hours < 24) return `${hours}h`
  const days = Math.floor(hours / 24)
  if (days < 30) return `${days}d`
  const months = Math.floor(days / 30)
  if (months < 12) return `${months}mo`
  return `${Math.floor(days / 365)}y`
}"#;
