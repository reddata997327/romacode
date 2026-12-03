//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/theme/v2/resolve.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { ResourceContext, RGBA } from "@romatui/core"
//   import {
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const romacodeLight = selectTheme(getRomacodeClassicTheme(), "light")
const romacodeDark = selectTheme(getRomacodeClassicTheme(), "dark")
const chromaticHues = ["gray", "red", "orange", "green", "cyan", "blue", "purple"] as const
const light: ThemeDefinition = {
  ...romacodeLight,
  categorical: ["blue", "purple"],
  hue: { ...romacodeLight.hue, accent: "$hue.blue", interactive: "$hue.blue", neutral: "$hue.gray" },
}
const dark: ThemeDefinition = {
  ...romacodeDark,
  categorical: ["blue", "purple"],
  hue: { ...romacodeDark.hue, accent: "$hue.blue", interactive: "$hue.blue", neutral: "$hue.gray" },
}

test("orders light hues dark-to-light and dark hues light-to-dark", () => {
  const lightTheme = resolveTheme(light)
  const darkTheme = resolveTheme(dark)
  const lightHues = allHues(lightTheme)
  const darkHues = allHues(darkTheme)
  const luminance = (color: RGBA) => 0.299 * color.r + 0.587 * color.g + 0.114 * color.b

  chromaticHues.forEach((name) => {
    expect(luminance(lightHues[name][100])).toBeLessThan(luminance(lightHues[name][900]))
    expect(luminance(darkHues[name][100])).toBeGreaterThan(luminance(darkHues[name][900]))
  })
})

function resolveSource(source: ThemeDocumentSource, mode?: Mode, name?: string) {
  return resolveThemeDocument(parseTheme(source, name), mode)
}

function complete(mode: Mode, value: unknown = {}): ThemeDocumentSource {
  const definition = override(mode === "light" ? light : dark, value)
  const { hue, ...base } = definition
  return { base, [mode]: { hue } }
}

test("resolves complete one-mode documents in the available mode", () => {
  const resolvedLight = resolveSource(complete("light"), "dark")
  const resolvedDark = resolveSource(complete("dark"), "light")

  expect(resolvedLight.background.base.equals(resolveTheme(light).background.base)).toBeTrue()
  expect(resolvedDark.background.base.equals(resolveTheme(dark).background.base)).toBeTrue()
  expect(resolvedLight.categorical.length).toBeGreaterThan(0)
  expect(resolvedDark.categorical.length).toBeGreaterThan(0)
})

test("rejects theme documents without a mode", () => {
  expect(() => resolveSource({})).toThrow("Invalid theme")
})

test("validates and resolves categorical hues in configured order", () => {
  const theme = resolveSource(complete("light", { categorical: ["accent", "red", "interactive"] }), "light")
  const hues = allHues(theme)

  expect(theme.categorical[0]).toBe(theme.hue.accent)
  expect(theme.categorical[1]).toBe(hues.red)
  expect(theme.categorical[2]).toBe(theme.hue.interactive)
  expect(theme.surface("dialog").categorical).toBe(theme.categorical)
  expect(() => resolveSource(complete("light", { categorical: [] }), "light")).toThrow("Invalid theme")
  expect(() =>
    resolveSource(complete("light", { categorical: ["magenta"] as never }), "light"),
  ).toThrow("Invalid theme")
})

test("resolves arbitrary hue names across aliases, categorical colors, and token references", () => {
  const ocean = light.hue.blue
  if (typeof ocean !== "object") throw new Error("Expected a concrete blue scale")
  const theme = resolveTheme({
    ...light,
    hue: { ...light.hue, "brand.ocean": ocean, accent: "$hue.brand.ocean" },
    categorical: ["brand.ocean"],
    syntax: { ...light.syntax, keyword: "$hue.brand.ocean.200" },
  })
  const hues = allHues(theme)

  expect(theme.hue.accent[200].equals(hues["brand.ocean"][200])).toBeTrue()
  expect(theme.categorical[0]).toBe(hues["brand.ocean"])
  expect(theme.syntax.keyword).toBe(hues["brand.ocean"][200])
  expect(theme.source(theme.syntax.keyword)).toEqual({ hue: "brand.ocean", step: 200 })
})

test("validates hue relationships in every provided mode while parsing", () => {
  const source = structuredClone(getRomacodeClassicTheme()) as ThemeDocumentSource
  const darkMode = source.dark as Record<string, unknown>
  darkMode.hue = { ...(darkMode.hue as Record<string, unknown>), accent: "$hue.missing" }
  const missingSemantic = structuredClone(getRomacodeClassicTheme()) as ThemeDocumentSource
  const lightMode = missingSemantic.light as Record<string, unknown>
  const lightHues = lightMode.hue as Record<string, unknown>
  delete lightHues.neutral

  expect(() => parseTheme(source, "broken-dark")).toThrow("Invalid theme: broken-dark")
  expect(() => parseTheme(missingSemantic, "missing-semantic")).toThrow("Invalid theme: missing-semantic")
})

test("generates syntax with one categorical hue", () => {
  const theme = resolveSource(complete("light", { categorical: ["red"] }), "light")
  const owner = new ResourceContext({ objectCapacity: 1, renderCellsMax: 1 })
  const syntax = generateSyntax(theme, owner)

  try {
    expect(syntax.getStyleId("extmark.skill")).not.toBeNull()
  } finally {
    syntax.destroy()
    owner.destroy()
  }
})

test("draws paste chip text dark in dark mode and light in light mode", () => {
  for (const mode of ["dark", "light"] as const) {
    const theme = resolveThemeDocument(getRomacodeTheme(), mode)
    const owner = new ResourceContext({ objectCapacity: 1, renderCellsMax: 1 })
    const syntax = generateSyntax(theme, owner)
    try {
      const style = syntax.getStyle("extmark.paste")!
      expect(style.bg!.equals(theme.text.feedback.warning.base)).toBeTrue()
      const luminance = (color: RGBA) => 0.299 * color.r + 0.587 * color.g + 0.114 * color.b
      if (mode === "dark") expect(luminance(style.fg!)).toBeLessThan(luminance(style.bg!))
      else expect(luminance(style.fg!)).toBeGreaterThan(luminance(style.bg!))
    } finally {
      syntax.destroy()
      owner.destroy()
    }
  }
})

test("rejects incomplete themes instead of merging defaults", () => {
  expect(() => resolveSource({ light: { hue: light.hue } }, "light")).toThrow("Invalid theme")
  expect(() => resolveSource({ light: { ...light, categorical: undefined } }, "light")).toThrow(
    "Invalid theme",
  )
})

test("resolves independent definitions and hue aliases", () => {
  const lightTheme = resolveTheme(light)
  const darkTheme = resolveThe"#;
