//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/plugin-select.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { InputRenderable } from "@romatui/core"
//   import { testRender } from "@romatui/solid"
//   import { expect, test } from "bun:test"
//   import { mkdir } from "node:fs/promises"
//   import path from "node:path"
//   import type { Dialog } from "@romacode/plugin/tui/context"
//   import { createSignal } from "solid-js"
//   import { ConfigProvider } from "../src/config"
//   import { Keymap } from "../src/context/keymap"
//   import { ThemeProvider } from "../src/context/theme"
//   import { createDialogApi } from "../src/plugin/api"
//   import { DialogProvider, useDialog } from "../src/ui/dialog"
//   import { ToastProvider } from "../src/ui/toast"
//   import { emptyThemeSource, tmpdir } from "./fixture/fixture"
//   import { TestTuiContexts } from "./fixture/tui-environment"
//   import { createTuiResolvedConfig } from "./fixture/tui-runtime"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"async function mount(root: string) {
  const state = path.join(root, "state")
  await mkdir(state, { recursive: true })
  const dialog = Promise.withResolvers<Dialog>()

  function Fixture() {
    dialog.resolve(createDialogApi(useDialog(), (render) => render()))
    return null
  }

  const app = await testRender(
    () => (
      <TestTuiContexts directory={root} paths={{ home: root, state, worktree: root }}>
        <ConfigProvider config={createTuiResolvedConfig()}>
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
    ),
    { width: 80, height: 24, kittyKeyboard: true },
  )
  app.renderer.start()
  return { app, dialog: await dialog.promise }
}

async function opened(app: Awaited<ReturnType<typeof mount>>["app"], title: string) {
  await app.waitForFrame((frame) => frame.includes(title))
  await app.waitFor(() => app.renderer.currentFocusedEditor instanceof InputRenderable)
  // Focus re-renders the footer actions, so wait for a frame that presents their hits.
  await app.renderOnce()
}

function rows(frame: string, titles: string[]) {
  return titles.toSorted((left, right) => frame.indexOf(left) - frame.indexOf(right))
}

test("search orders enabled options across categories and receives every query", async () => {
  await using tmp = await tmpdir()
  const select = await mount(tmp.path)
  const calls: [string, string[]][] = []
  try {
    const chosen = select.dialog.select({
      title: "Projects",
      options: [
        { title: "Alpha", value: "alpha", category: "Recent" },
        { title: "Beta", value: "beta", category: "Pinned" },
        { title: "Gamma", value: "gamma", category: "Recent" },
        { title: "Delta", value: "delta", category: "Pinned", disabled: true },
      ],
      search: (query, options) => {
        calls.push([query, options.map((option) => option.value)])
        return options
          .filter((option) => option.title.toLowerCase().includes(query))
          .toSorted((left, right) => right.title.localeCompare(left.title))
      },
    })
    await opened(select.app, "Projects")
    const frame = select.app.captureCharFrame()
    expect(rows(frame, ["Alpha", "Beta", "Gamma"])).toEqual(["Gamma", "Beta", "Alpha"])
    expect(frame).not.toContain("Delta")
    expect(frame).toMatch(/Gamma +Recent/)
    expect(frame).toMatch(/Beta +Pinned/)

    await select.app.mockInput.typeText("l")
    await select.app.waitForFrame((frame) => !frame.includes("Gamma"))
    expect(select.app.captureCharFrame()).not.toContain("Delta")
    select.app.mockInput.pressEnter()

    expect(await chosen).toBe("alpha")
    expect(calls[0]).toEqual(["", ["alpha", "beta", "gamma"]])
    expect(calls.at(-1)).toEqual(["l", ["alpha", "beta", "gamma"]])
  } finally {
    select.app.renderer.destroy()
  }
})

test("search keeps the selected value when its results reorder", async () => {
  await using tmp = await tmpdir()
  const select = await mount(tmp.path)
  const [reversed, setReversed] = createSignal(false)
  try {
    const chosen = select.dialog.select({
      title: "Ranked",
      options: ["First", "Second", "Third", "Fourth"].map((title) => ({ title, value: title.toLowerCase() })),
      search: (_, options) => (reversed() ? options.toReversed() : options),
    })
    await opened(select.app, "Ranked")
    select.app.mockInput.pressArrow("down")
    setReversed(true)
    await select.app.waitForFrame((frame) => frame.indexOf("Fourth") < frame.indexOf("First"))
    select.app.mockInput.pressEnter()

    expect(await chosen).toBe("second")
  } finally {
    select.app.renderer.destroy()
  }
})

test("search keeps a query's first result when the same query reorders", async () => {
  await using tmp = await tmpdir()
  const select = await mount(tmp.path)
  const [reversed, setReversed] = createSignal(false)
  try {
    const chosen = select.dialog.select({
      title: "Ranked",
      options: ["First", "Second", "Third", "Fourth"].map((title) => ({ title, value: title.toLowerCase() })),
      search: (query, options) => {
        const matches = options.filter((option) => option.value.includes(query))
        return reversed() ? matches.toReversed() : matches
      },
    })
    await opened(select.app, "Ranked")
    await select.app.mockInput.typeText("r")
    await select.app.waitForFrame((frame) => !frame.includes("Second"))
    setReversed(true)
    await select.app.waitForFrame((frame) => frame.indexOf("Fourth") < frame.indexOf("First"))
    select.app.mockInput.pressEnter()

    expect(await chosen).toBe("first")
  } finally {
    select.app.renderer.destroy()
  }
})

test("search scrolls a moved or replaced selection into view", async () => {
  await using tmp = await tmpdir()
  const select = await mount(tmp.path)
  const items = Array.from({ length: 30 }, (_, index) => {
    const title = `Item ${String(index).padStart(2, "0")}`
    return { title, value: title }
  })
  const [results, setResults] = createSignal(items)
  try {
    const chosen = select.dialog.select({
      title: "Long",
      options: items,
      search: () => results(),
    })
    await opened(select.app, "Long")
    expect(select.app.captureCharFrame()).not.toContain("Item 29")

    setResults(items.toReversed())
    await select.app.waitForFrame((frame) => frame.includes("Item 00") && !frame.includes("Item 29"))
    setResults(items.slice(1).toReversed())
    await select.app.waitForFrame((frame) => frame.includes("Item 01") && !frame.includes("Item 00"))
    select.app.mockInput.pressEnter()

    expect(await chosen).toBe("Item 01")
  } finally {
    select.app.renderer.destroy()
  }
})

test("search ignores disabled records returned by the callback", async () => {
  await using "#;
