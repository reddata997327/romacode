//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/mini/theme.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { afterAll, beforeAll, expect, test } from "bun:test"
//   import path from "node:path"
//   import { RGBA, type CliRenderer, type TerminalColors } from "@romatui/core"
//   import { createTestRenderer } from "@romatui/core/testing"
//   import { resolveThemeDocument, selectTheme, type ResolvedTheme } from "@romacode/theme/tui"
//   import {
//   import { DEFAULT_THEMES, getRomacodeTheme, parseTheme } from "../../src/theme"
//   import { generateSystem } from "../../src/theme/system"
//   import { tmpdir } from "../fixture/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const tmp = await tmpdir()
const resources = await createTestRenderer({})
afterAll(async () => {
  resources.renderer.destroy()
  await resources.renderer.closed
})
const previousConfig = process.env.ROMACODE_CONFIG_DIR
beforeAll(() => {
  process.env.ROMACODE_CONFIG_DIR = tmp.path
})
afterAll(async () => {
  if (previousConfig === undefined) delete process.env.ROMACODE_CONFIG_DIR
  else process.env.ROMACODE_CONFIG_DIR = previousConfig
  await tmp[Symbol.asyncDispose]()
})

const palette = ["#15161e", "#f7768e", "#9ece6a", "#e0af68", "#7aa2f7", "#bb9af7", "#7dcfff", "#c0caf5"] as const

function terminalColors(input: Partial<TerminalColors> = {}, mode: "light" | "dark" = "dark"): TerminalColors {
  return {
    palette: Array.from({ length: 256 }, (_, index) => palette[index % palette.length]!),
    defaultBackground: mode === "light" ? "#fbf1c7" : "#1a1b26",
    defaultForeground: mode === "light" ? "#3c3836" : "#c0caf5",
    cursorColor: "#ff9e64",
    mouseForeground: null,
    mouseBackground: null,
    tekForeground: null,
    tekBackground: null,
    highlightBackground: "#33467c",
    highlightForeground: "#c0caf5",
    ...input,
  }
}

const emptyColors = terminalColors({
  palette: Array.from({ length: 256 }, () => null),
  defaultBackground: null,
  defaultForeground: null,
  cursorColor: null,
  highlightBackground: null,
  highlightForeground: null,
})

test("theme lookup does not allocate resources after renderer shutdown", async () => {
  const setup = await createTestRenderer({})
  const palette = Promise.withResolvers<TerminalColors>()
  setup.renderer.getPalette = () => palette.promise
  const pending = resolveRunTheme(setup.renderer)
  setup.renderer.destroy()
  await setup.renderer.closed
  palette.resolve(terminalColors())
  expect((await pending).block.syntax).toBeUndefined()
})

function renderer(
  input: {
    themeMode?: "dark" | "light"
    resolvedThemeMode?: "dark" | "light"
    colors?: TerminalColors
    fail?: boolean
  } = {},
) {
  return {
    nativeScene: resources.renderer.nativeScene,
    get themeMode() {
      return input.themeMode
    },
    waitForThemeMode: async () => input.resolvedThemeMode ?? input.themeMode ?? null,
    getPalette: async () => {
      if (input.fail) throw new Error("boom")
      return input.colors ?? terminalColors()
    },
  } as CliRenderer
}

function rgba(color: unknown) {
  expect(color).toBeInstanceOf(RGBA)
  if (!(color instanceof RGBA)) throw new Error("expected RGBA")
  return color
}

function expectFooter(actual: RunTheme, theme: ResolvedTheme) {
  const expected = {
    text: theme.text.base,
    muted: theme.text.muted,
    warning: theme.text.feedback.warning.base,
    error: theme.text.feedback.error.base,
    actionSecondaryText: theme.text.action.secondary.base,
    actionFocusedBg: theme.background.action.primary.focused,
    actionFocusedText: theme.text.action.primary.focused,
    formfieldText: theme.text.formfield.base,
    formfieldFocusedBg: theme.background.formfield.focused,
    formfieldFocusedText: theme.text.formfield.focused,
    selection: theme.text.formfield.selected,
    running: theme.hue.interactive[400],
    question: theme.hue.accent[400],
    permission: theme.hue.accent[400],
    success: theme.text.feedback.success.base,
    link: theme.markdown.link,
    shade: theme.background.raised.base,
    surface: theme.background.raised.base,
    pane: theme.background.raised.high,
    border: theme.border.base,
    line: theme.background.raised.high,
  }
  Object.entries(expected).forEach(([key, color]) => {
    expect(rgba(actual.footer[key as keyof typeof expected]).toInts()).toEqual(color.toInts())
  })
  expect(rgba(actual.background).intent).toBe("default")
}

test.each(["light", "dark"] as const)("preserves %s monochrome terminal defaults", async (mode) => {
  const theme = await resolveRunTheme(renderer({ fail: true }), { name: "unknown", mode }, true)
  expect(theme.block.syntax).toBeUndefined()
  expect(rgba(theme.footer.text).toInts().slice(0, 3)).toEqual(mode === "light" ? [0, 0, 0] : [255, 255, 255])
  for (const color of [
    theme.background,
    ...Object.values(theme.footer).flat(),
    ...Object.values(theme.splash),
    ...Object.values(theme.entry).flatMap((tone) => [tone.body, tone.start].filter(Boolean)),
    ...Object.values(theme.block),
  ]) {
    expect(rgba(color).intent).toBe("default")
  }
  if (mode === "dark") expect(await resolveRunTheme(renderer(), undefined, true)).toBe(RUN_THEME_MONO)
  expect(await resolveRunTheme(renderer({ fail: true, resolvedThemeMode: mode }), undefined, true)).toBe(theme)
  const term = renderer({ themeMode: mode })
  let queries = 0
  term.getPalette = async () => {
    queries++
    return terminalColors()
  }
  expect(await resolveRunTheme(term, { mode: mode === "light" ? "dark" : "light" }, true)).toBe(theme)
  expect(queries).toBe(0)
})

test.each(["light", "dark"] as const)("uses shared %s defaults and named built-in themes", async (mode) => {
  const colors = terminalColors({}, mode)
  for (const name of [undefined, "romacode", "tokyonight"] as const) {
    const theme = await resolveRunTheme(renderer({ colors }), { name, mode })
    const expected = resolveThemeDocument(
      name === undefined || name === "romacode" ? getRomacodeTheme() : parseTheme(DEFAULT_THEMES[name]),
      mode,
    )
    try {
      expectFooter(theme, expected)
      expect(rgba(theme.background).toInts()).toEqual(RGBA.fromHex(colors.defaultBackground!).toInts())
      expect(theme.footer.categorical.map((color) => rgba(color).toInts())).toEqual(
        expected.categorical.map((scale) => scale[400].toInts()),
      )
      expect(theme.block.syntax?.getAllStyles().size).toBeGreaterThan(0)
      for (const color of [
        theme.entry.user.body,
        theme.entry.assistant.body,
        theme.block.text,
        ...Object.values(theme.splash),
      ]) {
        expect(rgba(color).intent).toBe("indexed")
        expect(rgba(color).slot).toBeLess"#;
