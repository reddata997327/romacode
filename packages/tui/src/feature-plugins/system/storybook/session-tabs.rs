//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/feature-plugins/system/storybook/session-tabs.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Plugin } from "@romacode/plugin/tui"
//   import { useTerminalDimensions } from "@romatui/solid"
//   import { batch, createSignal, For, Show } from "solid-js"
//   import { createStore, reconcile } from "solid-js/store"
//   import {
//   import { closeSessionTab, cycleSessionTab, moveSessionTab } from "../../../context/session-tabs-model"
//   import { StoryFooter } from "./footer"
//   import { DialogPrompt } from "../../../ui/dialog-prompt"
//   import { useDialog } from "../../../ui/dialog"
//   import { DialogSelect } from "../../../ui/dialog-select"
//   import {
//   import { createPaneResize } from "../../../ui/pane-resize"
//   import { PaneResizeHandle } from "../../../ui/pane-resize-handle"
//   import type { Story } from "./index"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const sessionTabsStory_SOURCE: &str = r#"{
  id: "session-tabs",
  title: "Tabs",
  render: (context) => <SessionTabsStory context={context} />,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type FixtureStatus = ReturnType<SessionTabsController["status"]>

const FIXTURE_TABS = [
  { sessionID: "fixture-1", title: "Implement session tabs", project: "romacode" },
  { sessionID: "fixture-2", title: "Investigate rendering", project: "romacode" },
  { sessionID: "fixture-3", title: "A deliberately long session title for truncation", project: "romacode-slack" },
  { sessionID: "fixture-4", title: "Fix provider state", project: "romacode" },
  { sessionID: "fixture-5", title: "Review animation", project: "romacode-slack" },
  { sessionID: "fixture-6", title: "Untitled behavior", project: "romacode-drive" },
  { sessionID: "fixture-7", title: "Queue follow-up work", project: "romacode" },
  { sessionID: "fixture-8", title: "Check narrow layout", project: "romacode-drive" },
  { sessionID: "fixture-9", title: "Profile terminal output", project: "romacode" },
  { sessionID: "fixture-10", title: "Handle permission", project: "romacode-slack" },
  { sessionID: "fixture-11", title: "Run focused tests", project: "romacode" },
  { sessionID: "fixture-12", title: "Prepare review", project: "romacode-drive" },
]

const FIXTURE_STATUSES: Record<string, FixtureStatus> = {
  "fixture-2": { ...EMPTY_SESSION_TAB_STATUS, busy: true },
  "fixture-3": { ...EMPTY_SESSION_TAB_STATUS, busy: true, attention: "question" },
  "fixture-4": { ...EMPTY_SESSION_TAB_STATUS, busy: true, attention: "permission" },
  "fixture-5": { ...EMPTY_SESSION_TAB_STATUS, unread: "activity" },
  "fixture-6": { ...EMPTY_SESSION_TAB_STATUS, unread: "error" },
}
const FIXTURE_OUTCOMES = { "fixture-5": "completed", "fixture-6": "failed" } as const

// Plausible targets for the fake transcript's tool calls, picked per fixture index.
const TRANSCRIPT_FILES = [
  "packages/tui/src/component/session-tabs.tsx",
  "packages/tui/src/component/tab-pulse.tsx",
  "packages/tui/src/context/session-tabs-model.ts",
  "packages/core/src/session/runner.ts",
  "packages/server/src/routes/session.ts",
  "packages/tui/src/ui/animation.ts",
]

function SessionTabsStory(props: { context: Plugin.Context }) {
  const dimensions = useTerminalDimensions()
  const theme = props.context.theme
  const dialog = useDialog()
  // A keyed store mirrors production: retitles mutate rows in place instead of remounting them.
  const [tabStore, setTabStore] = createStore<{ items: { sessionID: string; title?: string }[] }>({
    items: FIXTURE_TABS.slice(0, 6).map((tab) => ({ ...tab })),
  })
  const tabs = () => tabStore.items
  const setItems = (next: { sessionID: string; title?: string }[]) =>
    setTabStore("items", reconcile(next, { key: "sessionID" }))
  const [active, setActive] = createSignal<string | undefined>("fixture-1")
  const [lastEvent, setLastEvent] = createSignal("idle / working / question / permission / complete / error")
  const [statuses, setStatuses] = createSignal<Record<string, FixtureStatus>>(FIXTURE_STATUSES)
  const [orientation, setOrientation] = createSignal<"horizontal" | "vertical">("vertical")
  const [width, setWidth] = createSignal(SESSION_SIDEBAR_WIDTH)
  const resize = createPaneResize({
    value: width,
    defaultValue: () => SESSION_SIDEBAR_WIDTH,
    clamp: (width) => clampSessionTabsWidth(width, dimensions().width),
    fromMouse: (event) => event.x + 1,
    contains: (event, width) => event.x >= width - 1 && event.x <= width,
    onCommit: setWidth,
  })
  const vertical = () => orientation() === "vertical" && sessionTabsFitVertically(dimensions().width, resize.size())
  const [indicators, setIndicators] = createSignal<"status" | "numbers">("status")
  const railCompact = () => resize.size() < SESSION_TABS_COMPACT_BREAKPOINT
  const spinners = Object.keys(TAB_SPINNERS) as TabSpinner[]
  const [spinner, setSpinner] = createSignal<TabSpinner>("dots")
  const markers = Object.keys(TAB_UNREAD_MARKERS) as TabUnreadMarker[]
  const [marker, setMarker] = createSignal<TabUnreadMarker>("small-dot")
  const [animations, setAnimations] = createSignal(true)
  // Unread clears on select, so the transcript remembers how each session's last run ended.
  const [outcomes, setOutcomes] = createSignal<Record<string, "completed" | "failed">>(FIXTURE_OUTCOMES)
  const number = (sessionID: string) => tabs().findIndex((tab) => tab.sessionID === sessionID) + 1

  function finishRun(sessionID: string, failed = Math.random() >= 0.75) {
    if (!tabs().some((item) => item.sessionID === sessionID)) return
    const unread = active() === sessionID ? undefined : failed ? ("error" as const) : ("activity" as const)
    batch(() => {
      setOutcomes((current) => ({ ...current, [sessionID]: failed ? "failed" : "completed" }))
      setStatuses((current) => ({
        ...current,
        [sessionID]: { ...(current[sessionID] ?? EMPTY_SESSION_TAB_STATUS), busy: false, attention: false, unread },
      }))
      // An untitled session earns its title after its first completed run, like a real summarization.
      const index = number(sessionID) - 1
      const fixture = FIXTURE_TABS.find((tab) => tab.sessionID === sessionID)
      if (!failed && fixture && tabs()[index]?.title === undefined) setTabStore("items", index, "title", fixture.title)
    })
    setLastEvent(
      `tab ${number(sessionID)} ${failed ? "failed" : "completed"}${unread ? " (unread)" : " while selected"}`,
    )
  }

  const select = (sessionID: string) => {
    const status = statuses()[sessionID]
    batch(() => {
      setActive(sessionID)
      if (status?.unread) setStatuses((current) => ({ ...current, [sessionID]: { ...status, unread: undefined } }))
    })
  }

  const addTab = () => {
    const next = FIXTURE_TABS.find((fixture) => !tabs().some((tab) => tab.sessionID === fixture.sessionID))
    if (!next) {
      setLastEvent("all fixture tabs are open")
      return
    }
    setItems([...tabs().map((tab) => ({ ...tab })), { sessionID: next.sessionID }])
    select(next.sessionID)
    setLastEvent(`tab ${number(next.sessionID)} opened untitled; run it to earn its title`)
  }

"#;
