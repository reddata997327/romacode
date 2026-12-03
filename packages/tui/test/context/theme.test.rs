//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/context/theme.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { CliRenderEvents, RGBA, type TerminalColors } from "@opentui/core"
//   import { testRender } from "@opentui/solid"
//   import { expect, test } from "bun:test"
//   import { resolveThemeDocument } from "@romacode/theme/tui"
//   import { ConfigProvider, useConfig, type Info } from "../../src/config"
//   import { ThemeProvider, useTheme, useThemes } from "../../src/context/theme"
//   import { getRomacodeTheme, getRomacodeClassicTheme } from "../../src/theme"
//   import { emptyThemeSource, tmpdir } from "../fixture/fixture"
//   import { TestTuiContexts } from "../fixture/tui-environment"
//   import { createTuiResolvedConfig } from "../fixture/tui-runtime"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** @jsxImportSource @opentui/solid */










// OpenTUI emits palette again when an OSC reply arrives after its query ended at DA1.
test("the system theme follows a palette reply that arrives after the query", async () => {
  await using temporary = await tmpdir()
  const settings: Info = { theme: { name: "system" } }
  let theme!: ReturnType<typeof useTheme>
  let themes!: ReturnType<typeof useThemes>
  function Probe() {
    theme = useTheme()
    themes = useThemes()
    return null
  }
  const app = await testRender(() => (
    <TestTuiContexts paths={{ state: temporary.path }}>
      <ConfigProvider
        config={createTuiResolvedConfig(settings)}
        service={{ get: async () => settings, update: async () => settings }}
      >
        <ThemeProvider mode="dark" source={emptyThemeSource}>
          <Probe />
        </ThemeProvider>
      </ConfigProvider>
    </TestTuiContexts>
  ))
  const colors = (fg: string): TerminalColors => ({
    palette: [],
    defaultForeground: fg,
    defaultBackground: "#000000",
    cursorColor: null,
    mouseForeground: null,
    mouseBackground: null,
    tekForeground: null,
    tekBackground: null,
    highlightBackground: null,
    highlightForeground: null,
  })
  try {
    app.renderer.getPalette = async () => colors("#aaaaaa")
    app.renderer.start()
    await app.waitFor(() => themes !== undefined)
    themes.afterPaint()
    await app.waitFor(() => theme.text.base.equals(RGBA.fromHex("#aaaaaa")))
    app.renderer.emit(CliRenderEvents.PALETTE, colors("#123456"))
    expect(theme.text.base.equals(RGBA.fromHex("#123456"))).toBeTrue()
  } finally {
    app.renderer.destroy()
  }
})

test("names the new theme romacode and the previous one romacode-classic", async () => {
  await using temporary = await tmpdir()
  const settings: Info = { theme: { name: "romacode" } }
  let config!: ReturnType<typeof useConfig>
  let themes!: ReturnType<typeof useThemes>
  let theme!: ReturnType<typeof useTheme>
  function Probe() {
    config = useConfig()
    themes = useThemes()
    theme = useTheme()
    return null
  }
  const app = await testRender(() => (
    <TestTuiContexts paths={{ state: temporary.path }}>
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
        <ThemeProvider mode="dark" source={emptyThemeSource}>
          <Probe />
        </ThemeProvider>
      </ConfigProvider>
    </TestTuiContexts>
  ))

  try {
    app.renderer.start()
    await app.waitForFrame(() => themes !== undefined)
    const newTheme = resolveThemeDocument(getRomacodeTheme(), "dark").background.base
    const classic = resolveThemeDocument(getRomacodeClassicTheme(), "dark").background.base
    expect(theme.background.base.equals(newTheme)).toBeTrue()
    expect(themes.set("romacode-classic")).toBeTrue()
    expect(theme.background.base.equals(classic)).toBeTrue()
    expect(themes.set("romacode2")).toBeTrue()
    expect(theme.background.base.equals(newTheme)).toBeTrue()

    // The names do not depend on the new designs experiment.
    await config.update((draft) => {
      draft.experimental = { "new-designs": false }
    })
    expect(theme.background.base.equals(newTheme)).toBeTrue()
    expect(themes.has("romacode-classic")).toBeTrue()
  } finally {
    app.renderer.destroy()
  }
})

test("removing theme or theme.name from config reverts to romacode", async () => {
  await using temporary = await tmpdir()
  let settings: Info = { theme: { name: "gruvbox", mode: "light" } }
  let config!: ReturnType<typeof useConfig>
  let themes!: ReturnType<typeof useThemes>
  let theme!: ReturnType<typeof useTheme>
  function Probe() {
    config = useConfig()
    themes = useThemes()
    theme = useTheme()
    return null
  }
  const app = await testRender(
    () => (
      <TestTuiContexts paths={{ state: temporary.path }}>
        <ConfigProvider
          config={createTuiResolvedConfig(settings)}
          service={{
            get: async () => structuredClone(settings),
            update: async (update) => {
              const next = structuredClone(settings)
              update(next)
              settings = next
              return structuredClone(settings)
            },
          }}
        >
          <ThemeProvider mode="dark" source={emptyThemeSource}>
            <Probe />
          </ThemeProvider>
        </ConfigProvider>
      </TestTuiContexts>
    ),
    { width: 20, height: 2 },
  )

  try {
    await app.renderOnce()
    const romacodeLight = resolveThemeDocument(getRomacodeTheme(), "light").background.base
    expect(themes.selected).toBe("gruvbox")
    expect(themes.mode()).toBe("light")
    expect(theme.background.base.equals(romacodeLight)).toBeFalse()

    // Removing theme.name reverts to romacode while preserving pinned mode.
    await config.update((draft) => {
      delete draft.theme?.name
    })
    await app.renderOnce()
    expect(themes.selected).toBe("romacode")
    expect(themes.mode()).toBe("light")
    expect(theme.background.base.equals(romacodeLight)).toBeTrue()

    // Re-applying a theme and removing the entire theme block also reverts to romacode.
    await config.update((draft) => {
      draft.theme = { name: "gruvbox", mode: "light" }
    })
    await app.renderOnce()
    expect(themes.selected).toBe("gruvbox")
    expect(theme.background.base.equals(romacodeLight)).toBeFalse()

    await config.update((draft) => {
      delete draft.theme
    })
    await app.renderOnce()
    expect(themes.selected).toBe("romacode")
    expect(theme.background.base.equals(romacodeLight)).toBeTrue()
  } finally {
    app.renderer.destroy()
  }
})"#;
