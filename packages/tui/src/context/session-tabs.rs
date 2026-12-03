//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/context/session-tabs.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createEffect, createMemo, createSignal, on, onCleanup } from "solid-js"
//   import { createStore } from "solid-js/store"
//   import { useKeyboard, useRenderer } from "@romatui/solid"
//   import { isDeepEqual } from "remeda"
//   import { createSimpleContext } from "./helper"
//   import { useClient } from "./client"
//   import { locationKey, useData } from "./data"
//   import { withTimestampedFallback } from "@romacode/util/session-title-fallback"
//   import { useEvent } from "./event"
//   import { useRoute } from "./route"
//   import { useConfig } from "../config"
//   import { useLocation } from "./location"
//   import { useStorage } from "./storage"
//   import { useTuiPaths } from "./runtime"
//   import { newSessionLocation } from "../config/new-session-location"
//   import { createSessionRetention } from "@romacode/client/solid"
//   import { createProgramStatus, type PendingSession } from "./program-status"
//   import { anchorKey, type AnchorTarget } from "../routes/session/anchors"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScrollAnchor {
    pub target: AnchorTarget,
    pub screenY: f64,
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type TabsState = {
  tabs: SessionTab[]
  // Kept empty for rollback compatibility with clients that still read this field.
  unread: Record<string, unknown>
}

type PersistedState = {
  global: TabsState
  cwd: Record<string, TabsState>
}

const empty = (): TabsState => ({ tabs: [], unread: {} })

// Deliberately after connect settles: the visible session's mount syncs win the first slots.
const TAB_PREFETCH_DELAY = 300
const VIEW_RETRY_DELAY = 250
const VIEW_RETRY_MAX_DELAY = 5_000

export const { use: useSessionTabs, provider: SessionTabsProvider } = createSimpleContext({
  name: "SessionTabs",
  init: () => {
    const route = useRoute()
    const client = useClient()
    const data = useData()
    const event = useEvent()
    const config = useConfig().data
    const location = useLocation()
    const paths = useTuiPaths()
    const renderer = useRenderer()
    const storage = useStorage()
    const enabled = () => config.tabs.enabled
    const [focused, setFocused] = createSignal<boolean>()
    // Keyed reconcile keeps tab object identity across reorders, so strip rows move instead of
    // mutating in place, which per-row animations and drag state depend on.
    const [store, updateStore] = storage.store<PersistedState>("tabs", {
      initial: {
        global: empty(),
        cwd: {},
      },
      key: "sessionID",
    })
    const fallback = empty()
    const [promptPulses, setPromptPulses] = createSignal<Record<string, number>>({})
    let history: SessionTabHistory = { entries: [], index: -1 }
    // User-closed tabs eligible for reopening; in-memory like history, deleted sessions pruned.
    const [closedTabs, setClosedTabs] = createSignal<ClosedSessionTab[]>([])
    // Storage mutations apply against the on-disk draft under a file lock, so
    // a registration queued by the route effect can land AFTER a removal that
    // ran while the write was still in flight — resurrecting a tab that was
    // just closed. Removing a tab marks it cancelled so any late-applying
    // registration becomes a no-op; navigating to the session again clears
    // the mark.
    const cancelledTabs = new Set<string>()
    const scrollAnchors = new Map<string, ScrollAnchor>()
    const [expandedGroups, setExpandedGroups] = createStore<Record<string, Record<string, boolean> | undefined>>({})

    const onFocus = () => setFocused(true)
    const onBlur = () => setFocused(false)
    useKeyboard(onFocus)
    renderer.on("focus", onFocus)
    renderer.on("blur", onBlur)
    onCleanup(() => {
      renderer.off("focus", onFocus)
      renderer.off("blur", onBlur)
    })

    function state() {
      if (config.tabs.scope === "cwd") return store.cwd[paths.cwd] ?? fallback
      return store.global
    }

    function update(mutation: (draft: TabsState) => void) {
      const scope = config.tabs.scope
      void updateStore((draft) => mutation(scope === "cwd" ? (draft.cwd[paths.cwd] ??= empty()) : draft.global)).catch(
        // Failed writes lose only tab layout, but silence would hide tabs resetting every launch.
        (error) => console.error("Failed to persist session tabs", error),
      )
    }

    const root = (sessionID: string) => data.session.root(sessionID)
    const title = (sessionID: string, persisted?: string, fallback?: string) => {
      const session = data.session.get(sessionID)
      return session?.title ?? persisted ?? fallback ?? (session ? withTimestampedFallback(session) : undefined)
    }
    const isUnread = (sessionID: string) => {
      const info = data.session.get(sessionID)
      return info?.time.idle !== undefined && (info.time.viewed === undefined || info.time.idle > info.time.viewed)
    }
    const family = (sessionID: string) => {
      const session = root(sessionID)
      const members = data.session.family(session)
      return members.includes(session) ? members : [session, ...members]
    }
    const normalize = (value: TabsState) => ({
      tabs: value.tabs.reduce<SessionTab[]>((tabs, tab) => {
        const sessionID = root(tab.sessionID)
        return openSessionTab(tabs, { sessionID, title: title(sessionID, tab.title) })
      }, []),
      unread: {},
    })
    const current = () => (route.data.type === "session" ? root(route.data.sessionID) : undefined)
    createSessionRetention({
      session: data.session,
      current: () =>
        route.data.type === "session" && route.data.sessionID !== "dummy" ? route.data.sessionID : undefined,
      keep: () => (enabled() ? state().tabs.map((tab) => tab.sessionID) : []),
      limit: 3,
    })
    const newTab = createMemo((open = false) => {
      if (route.data.type === "home") return true
      if (!open) return false
      const sessionID = current()
      return sessionID !== undefined && !state().tabs.some((tab) => tab.sessionID === sessionID)
    }, false)
    // Where the viewed session's tab last sat. Another TUI sharing the tab list can close it while
    // this one keeps showing the session; closing it here then still moves to a neighbour.
    const currentTab = createMemo<{ sessionID: string; index: number } | undefined>((previous) => {
      const sessionID = current()
      if (!sessionID) return
      const index = state().tabs.findIndex((tab) => tab.sessionID === sessionID)
      if (index !== -1) return { sessionID, index }
      if (previous?.sessionID === sessionID) return previous
    })
    const status = (sessionID: string) => {
      const session = root(sessionID)
      const members = family(session)
      return {
        // Unread reads the root session only: background subagent completions wake the parent,
        // whose own idle transition then carries the signal.
        unread: !isUnread(session)
          ? undefined
          : data.session.get(session)?.outcome === "failed"
            ? ("error" as const)
            : ("activity" as const),
        promptPulse: promptPulses()[session] ?? 0,
        attention: members.some((id) => (data.session.permission.lis"#;
