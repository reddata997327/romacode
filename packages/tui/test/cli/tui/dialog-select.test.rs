//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/cli/tui/dialog-select.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { InputRenderable, ScrollBoxRenderable, type Renderable, type RGBA } from "@opentui/core"
//   import { testRender } from "@opentui/solid"
//   import { expect, test } from "bun:test"
//   import { mkdir } from "node:fs/promises"
//   import path from "node:path"
//   import { batch, createSignal, onCleanup, onMount } from "solid-js"
//   import { dialogWidth } from "../../../src/ui/dialog"
//   import {
//   import { truncateFilePath } from "../../../src/ui/file-path"
//   import { getRomacodeClassicTheme } from "../../../src/theme"
//   import { resolveThemeDocument } from "@romacode/theme/tui"
//   import { stringWidth } from "../../../src/util/string-width"
//   import { emptyThemeSource, tmpdir } from "../../fixture/fixture"
//   import { TestTuiContexts } from "../../fixture/tui-environment"
//   import { createTuiResolvedConfig } from "../../fixture/tui-runtime"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** @jsxImportSource @opentui/solid */















async function renderSelect(
  root: string,
  options: DialogSelectOption<string>[],
  onGlobal: () => void,
  onRow: (option: DialogSelectOption<string>) => void,
  current?: string,
  settings: Parameters<typeof createTuiResolvedConfig>[0] = {},
) {
  const state = path.join(root, "state")
  await mkdir(state, { recursive: true })
  const config = createTuiResolvedConfig(settings)
  const [{ ConfigProvider }, { ThemeProvider }, { Keymap }, { DialogProvider }, { DialogSelect }, { ToastProvider }] =
    await Promise.all([
      import("../../../src/config"),
      import("../../../src/context/theme"),
      import("../../../src/context/keymap"),
      import("../../../src/ui/dialog"),
      import("../../../src/ui/dialog-select"),
      import("../../../src/ui/toast"),
    ])

  function Harness() {
    function Select() {
      onCleanup(Keymap.use().mode.push("modal"))
      return (
        <DialogSelect
          title="Items"
          options={options}
          current={current}
          actions={[
            {
              command: "dialog.move_session.delete",
              title: "delete",
              onTrigger: onRow,
            },
            {
              command: "dialog.move_session.new",
              title: "new",
              selection: "none",
              onTrigger: onGlobal,
            },
          ]}
        />
      )
    }

    return (
      <TestTuiContexts directory={root} paths={{ home: root, state, worktree: root }}>
        <ConfigProvider config={config}>
          <Keymap.Provider>
            <ThemeProvider mode="dark" source={emptyThemeSource}>
              <ToastProvider>
                <DialogProvider>
                  <Select />
                </DialogProvider>
              </ToastProvider>
            </ThemeProvider>
          </Keymap.Provider>
        </ConfigProvider>
      </TestTuiContexts>
    )
  }

  const app = await testRender(() => <Harness />, { width: 80, height: 20, kittyKeyboard: true })
  app.renderer.start()
  await app.waitForFrame((frame) => frame.includes("Items"))
  await app.waitFor(() => app.renderer.currentFocusedEditor instanceof InputRenderable)
  return app
}

async function mountSelect<T>(
  root: string,
  initial: DialogSelectOption<T>[],
  current?: T,
  focusCurrent?: boolean,
  select?: Pick<
    DialogSelectProps<T>,
    "flat" | "ref" | "onFilter" | "renderFilter" | "onCancel" | "focusTarget" | "search"
  >,
) {
  const state = path.join(root, "state")
  await mkdir(state, { recursive: true })
  const config = createTuiResolvedConfig()
  const [
    { ConfigProvider },
    { ThemeProvider },
    { Keymap },
    { DialogProvider, useDialog },
    { DialogSelect },
    { ToastProvider },
  ] = await Promise.all([
    import("../../../src/config"),
    import("../../../src/context/theme"),
    import("../../../src/context/keymap"),
    import("../../../src/ui/dialog"),
    import("../../../src/ui/dialog-select"),
    import("../../../src/ui/toast"),
  ])

  const selected: T[] = []
  const moved: T[] = []
  let replaceOptions!: (options: DialogSelectOption<T>[]) => void
  let replaceCurrent!: (value: T | undefined) => void

  function Harness() {
    const [options, setOptions] = createSignal(initial)
    replaceOptions = setOptions
    const [value, setCurrent] = createSignal(current)
    replaceCurrent = (value) => setCurrent(() => value)

    function Fixture() {
      const dialog = useDialog()
      onMount(() =>
        dialog.replace(() => (
          <DialogSelect
            title="Mutable options"
            options={options()}
            current={value()}
            focusCurrent={focusCurrent}
            {...select}
            onMove={(option) => moved.push(option.value)}
            onSelect={(option) => selected.push(option.value)}
          />
        )),
      )
      return null
    }

    return (
      <TestTuiContexts directory={root} paths={{ home: root, state, worktree: root }}>
        <ConfigProvider config={config}>
          <Keymap.Provider>
            <ThemeProvider mode="dark" source={emptyThemeSource}>
              <ToastProvider>
                <DialogProvider>
                  <Fixture />
                </DialogProvider>
              </ToastProvider>
            </ThemeProvider>
          </Keymap.Provider>
        </ConfigProvider>
      </TestTuiContexts>
    )
  }

  const app = await testRender(() => <Harness />, { width: 80, height: 24, kittyKeyboard: true })
  app.renderer.start()
  await app.waitForFrame((frame) => frame.includes("Mutable options"))
  if (select?.renderFilter !== false)
    await app.waitFor(() => app.renderer.currentFocusedEditor instanceof InputRenderable)
  return { app, moved, replaceOptions, replaceCurrent, selected }
}

test.each([true, false])("filter refs are ready when published with renderFilter=%s", async (renderFilter) => {
  await using tmp = await tmpdir()
  const queries: string[] = []
  const select = await mountSelect(
    tmp.path,
    [
      { title: "Alpha", value: "alpha" },
      { title: "Beta", value: "beta" },
    ],
    undefined,
    undefined,
    {
      renderFilter,
      ref: (ref) => ref.setFilter("beta"),
      onFilter: (query) => queries.push(query),
    },
  )
  try {
    expect(queries).toEqual(["beta"])
    if (!renderFilter) return
    expect(select.app.renderer.currentFocusedEditor?.plainText).toBe("beta")
    expect(select.app.captureCharFrame()).not.toContain("Alpha")
    select.app.mockInput.pressEnter()
    await select.app.waitFor(() => select.selected.length === 1)
    expect(select.selected).toEqual(["beta"])
  } finally {
    select.app.renderer.destroy()
  }
})

test("Escape clears text selection before invoking a custom back action", async () => {
  await using tmp = await tmpdir()
  let cancelled = 0
  const select = await mountSelect(tmp.path, [{ title: "Alpha", value: "alpha" }], undefined, undefined, {
    onCancel: () => cance"#;
