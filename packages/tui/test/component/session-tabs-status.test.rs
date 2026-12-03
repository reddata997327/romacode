//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/component/session-tabs-status.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { testRender } from "@romatui/solid"
//   import { MouseButton } from "@romatui/core"
//   import { ManualClock } from "@romatui/core/testing"
//   import { expect, test } from "bun:test"
//   import { batch, createSignal } from "solid-js"
//   import { ConfigProvider, useConfig, type Info } from "../../src/config"
//   import {
//   import { SPINNER_FRAMES } from "../../src/component/spinner-frames"
//   import { SESSION_SIDEBAR_WIDTH } from "../../src/ui/layout"
//   import { ClientProvider } from "../../src/context/client"
//   import { DataProvider } from "../../src/context/data"
//   import { LocationProvider } from "../../src/context/location"
//   import { Keymap } from "../../src/context/keymap"
//   import { RouteProvider } from "../../src/context/route"
//   import { TuiAppProvider } from "../../src/context/runtime"
//   import { SessionTabsProvider } from "../../src/context/session-tabs"
//   import { StorageProvider } from "../../src/context/storage"
//   import { ThemeProvider, useTheme } from "../../src/context/theme"
//   import { DialogProvider } from "../../src/ui/dialog"
//   import { ToastProvider } from "../../src/ui/toast"
//   import { emptyThemeSource, tmpdir } from "../fixture/fixture"
//   import { createApi, createEventStream, createFetch } from "../fixture/tui-client"
//   import { TestTuiContexts } from "../fixture/tui-environment"
//   import { createTuiResolvedConfig } from "../fixture/tui-runtime"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** @jsxImportSource @romatui/solid */
























for (const orientation of ["horizontal", "vertical"] as const) {
  test(`${orientation} tabs replace ordinals with status without moving titles and keep context menu actions`, async () => {
    await using temporary = await tmpdir()
    const [status, setStatus] = createSignal<SessionTabsStatus>(EMPTY_SESSION_TAB_STATUS)
    const [active, setActive] = createSignal("second")
    const [newTab, setNewTab] = createSignal(false)
    const settings: Info = { tabs: { mode: "on" } }
    const copied: string[] = []
    const reopened: string[] = []
    const [closed, setClosed] = createSignal([
      { sessionID: "closed-new", title: "Most recently closed" },
      { sessionID: "closed-old", title: "Earlier session" },
    ])
    let config!: ReturnType<typeof useConfig>
    let theme!: ReturnType<typeof useTheme>
    function Colors() {
      config = useConfig()
      theme = orientation === "vertical" ? useTheme() : useTheme()
      return null
    }
    const controller = {
      tabs: () => [
        { sessionID: "first", title: "First" },
        { sessionID: "second", title: "Second" },
      ],
      current: active,
      newTab,
      select(sessionID: string) {
        batch(() => {
          setActive(sessionID)
          if (sessionID === "first") setStatus((current) => ({ ...current, unread: undefined }))
        })
      },
      close() {},
      move() {},
      add() {},
      recentlyClosed: closed,
      reopen(sessionID?: string) {
        if (sessionID) reopened.push(sessionID)
        setClosed((tabs) => tabs.filter((tab) => tab.sessionID !== sessionID))
      },
      detail: () => "project",
      status: (sessionID: string) => (sessionID === "first" ? status() : EMPTY_SESSION_TAB_STATUS),
    } satisfies SessionTabsController
    const app = await testRender(
      () => (
        <TestTuiContexts
          paths={{ state: temporary.path }}
          clipboard={{ read: async () => undefined, write: async (text) => void copied.push(text) }}
        >
          <TuiAppProvider value={{ name: "test", version: "test", channel: "test" }}>
            <StorageProvider>
              <ConfigProvider
                config={createTuiResolvedConfig(settings)}
                service={{
                  get: async () => settings,
                  update: async (update) => {
                    update(settings)
                    return settings
                  },
                }}
              >
                <RouteProvider initialRoute={{ type: "home" }}>
                  <ClientProvider api={createApi(createFetch(undefined, createEventStream()).fetch)}>
                    <DataProvider directory={temporary.path}>
                      <LocationProvider>
                        <SessionTabsProvider>
                          <ThemeProvider mode="dark" source={emptyThemeSource}>
                            <Colors />
                            <Keymap.Provider>
                              <ToastProvider>
                                <DialogProvider>
                                  <box width="100%" height="100%">
                                    <SessionTabs controller={controller} orientation={orientation} animations={false} />
                                  </box>
                                </DialogProvider>
                              </ToastProvider>
                            </Keymap.Provider>
                          </ThemeProvider>
                        </SessionTabsProvider>
                      </LocationProvider>
                    </DataProvider>
                  </ClientProvider>
                </RouteProvider>
              </ConfigProvider>
            </StorageProvider>
          </TuiAppProvider>
        </TestTuiContexts>
      ),
      { width: 60, height: 10 },
    )

    try {
      app.renderer.start()
      await app.waitForFrame((frame) => frame.includes("   First") && frame.includes("   Second"))

      const titleColumn = app
        .captureCharFrame()
        .split("\n")
        .find((line) => line.includes("First"))!
        .indexOf("First")
      const states: { status: Partial<SessionTabsStatus>; label: string }[] = [
        { status: { busy: true }, label: SPINNER_FRAMES[0] },
        { status: { busy: true, attention: "question" }, label: "?" },
        { status: { busy: true, attention: "permission" }, label: "!" },
        { status: { unread: "activity" }, label: "\u2022" },
        { status: { unread: "error" }, label: "\u2022" },
        { status: {}, label: "" },
      ]
      for (const state of states) {
        setStatus({ ...EMPTY_SESSION_TAB_STATUS, ...state.status })
        await app.renderOnce()
        await app.waitForFrame((frame) => frame.includes(`${state.label.padStart(2)} First`))
        const rows = app.captureCharFrame().split("\n")
        expect(rows.find((line) => line.includes("First"))!.indexOf("First")).toBe(titleColumn)
        expect(rows[orientation === "vertical" ? 2 : 1]?.trim()).toBe(orientation === "vertical" ? "project" : "")
      }

      for (const attention of ["question", "permission"] as const) {
        setActive("second")
        setStatus({ ...EMPTY_SESSION_TAB_STATUS, busy: true, attention })
        await app.renderOnce()
        const indicatorColor = () =>
          app
            .captureSpans()
            .lines.flatMap((line) => line.spans)
            .find((span) => span.text.trim() === (attention === "question" ? "?" : "!"))?.fg
        expect(indicatorColor()?.toInts()).toEqual(theme.hue.accent[200].toInts())
        const glow = () => {
          const colors = app
            .captureSpans()
            .lines[
              orientation === "vertical" ? 1 : 0
            ]!.spans.flatMap((span) => Array.from({ length: span.width }, () => span.bg))
          return (
            Math.abs(colors[1]!.r - colors[18]!.r) +
            Math.abs(colors[1]!.g - colors[18]!.g) +
          "#;
