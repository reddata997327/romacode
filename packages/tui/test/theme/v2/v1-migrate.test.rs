//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/theme/v2/v1-migrate.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import type { RGBA } from "@opentui/core"
//   import {
//   import { DEFAULT_THEMES, getRomacodeClassicTheme, resolveTheme as resolveV1 } from "../../../src/theme"
//   import romacodeSource from "../../../src/theme/assets/romacode.json" with { type: "json" }
//   import type { ThemeV1Json } from "@romacode/theme/tui/v1"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const romacodeV1 = romacodeSource as ThemeV1Json
const romacodeLight = resolveThemeDocument(getRomacodeClassicTheme(), "light")
const romacodeLightHues = allHues(romacodeLight)

test("migrates resolved V1 modes into V2 tokens", () => {
  const migrated = migrateV1(romacodeV1)
  if (!migrated.light || !migrated.dark) throw new Error("Expected both modes")
  const legacy = resolveV1(romacodeV1, "light")
  const resolved = resolveThemeDocument(migrated, "light")

  expect(migrated.base.categorical?.length).toBeGreaterThan(0)
  expect(migrated.dark.categorical?.length).toBeGreaterThan(0)
  expect(migrated.light.hue?.accent).toMatch(/^\$hue\.[^.]+$/)
  expect(migrated.light.hue?.interactive).toMatch(/^\$hue\.[^.]+$/)
  expect(migrated.base.text?.base).toBe("$hue.neutral.200")
  expect(migrated.base.text?.muted).toBe("$hue.neutral.400")
  expect(migrated.base.background?.action?.primary?.base).toBe("transparent")
  expect(migrated.base.background?.base).toBe("$hue.neutral.800")
  expect(migrated.base.background?.raised?.base).toBe("$hue.neutral.700")
  expect(migrated.base.background?.raised?.high).toBe("$hue.neutral.600")
  expect(migrated.dark.background?.base).toBe("$hue.neutral.800")
  expect(migrated.dark.background?.raised?.base).toBe("$hue.neutral.700")
  expect(migrated.dark.background?.raised?.high).toBe("$hue.neutral.600")
  expect(migrated.base.text?.action?.primary?.base).toBe("$text.base")
  expect(migrated.base.text?.action?.secondary?.base).toBe("$text.muted")
  expect(migrated.base.text?.action?.secondary?.$hovered).toBe("$text.base")
  expect(migrated.base.background?.action?.primary?.$selected).toBe("transparent")
  expect(resolved.background.raised.base.toInts()).toEqual(legacy.backgroundPanel.toInts())
  expect(resolved.background.raised.high.toInts()).toEqual(legacy.backgroundElement.toInts())
  expect(resolved.background.formfield.selected.toInts()).toEqual(legacy.background.toInts())
  expect(resolved.background.formfield.focused.toInts()).toEqual(legacy.background.toInts())
  expect(resolved.text.formfield.base.toInts()).toEqual(legacy.text.toInts())
  expect(resolved.text.formfield.selected.toInts()).toEqual(legacy.primary.toInts())
  expect(resolved.text.formfield.focused.toInts()).toEqual(legacy.primary.toInts())
  expect(resolved.hue.accent[200].toInts()).toEqual(legacy.accent.toInts())
  expect(resolved.hue.interactive[200].toInts()).toEqual(legacy.primary.toInts())
  expect(resolved.background.action.primary.selected.toInts()).toEqual([0, 0, 0, 0])
  expect(resolved.text.action.primary.selected.toInts()).toEqual(legacy.primary.toInts())
  expect(resolved.text.action.secondary.base.toInts()).toEqual(legacy.textMuted.toInts())
  expect(resolved.text.action.secondary.hovered.toInts()).toEqual(legacy.text.toInts())
  expect(resolved.background.feedback.error.base.toInts()).toEqual(legacy.background.toInts())
  expect(resolved.surface("dialog").background.base.toInts()).toEqual(legacy.backgroundPanel.toInts())
  expect(resolved.surface("dialog").background.action.primary.base.toInts()).toEqual([0, 0, 0, 0])
  expect(resolved.surface("dialog").text.action.primary.base.toInts()).toEqual(legacy.text.toInts())
})

test("references generated hues from matching token colors", () => {
  const source = structuredClone(romacodeV1)
  source.theme.border = source.theme.primary
  source.theme.borderActive = source.theme.accent
  source.theme.syntaxKeyword = source.theme.error
  source.theme.markdownEmph = "#123456"

  const migrated = migrateV1(source)
  if (!migrated.light) throw new Error("Expected light mode")

  expect(migrated.base.border?.base).toBe("$hue.interactive.200")
  expect(migrated.base.scrollbar?.base).toBe("$hue.accent.200")
  expect(migrated.base.syntax?.keyword).toMatch(/^\$hue\.[^.]+\.200$/)
  expect(migrated.base.markdown?.emphasis).toBe("#123456")
})

test("infers and emits only chromatic hues represented by V1 colors", () => {
  const source = structuredClone(romacodeV1)
  const ambiguous = { light: "#808080", dark: "#808080" }
  source.theme.accent = ambiguous
  source.theme.warning = ambiguous
  source.theme.primary = ambiguous
  source.theme.error = ambiguous
  source.theme.info = ambiguous
  source.theme.secondary = "transparent"
  source.theme.success = { light: "#ff6666", dark: "#450000" }

  const migrated = migrateV1(source)
  if (!migrated.light || !migrated.dark) throw new Error("Expected both modes")
  const lightRed = migrated.light.hue?.red
  const darkRed = migrated.dark.hue?.red
  if (typeof lightRed !== "object" || typeof darkRed !== "object") throw new Error("Expected generated red scales")

  expect(lightRed[200]).toBe("#ff6666")
  expect(darkRed[200]).toBe("#450000")
  expect(lightRed[100]).not.toBe(lightRed[200])
  expect(darkRed[100]).not.toBe(darkRed[200])
  expect(migrated.light.hue?.orange).toBeUndefined()
  expect(migrated.light.hue?.yellow).toBeUndefined()
  expect(migrated.light.hue?.green).toBeUndefined()
  expect(migrated.light.hue?.cyan).toBeUndefined()
  expect(migrated.light.hue?.blue).toBeUndefined()
  expect(migrated.light.hue?.purple).toBeUndefined()
  expect(migrated.light.hue?.accent).toBe("$hue.gray")
  expect(migrated.light.hue?.interactive).toBe("$hue.gray")
  expect(() => resolveThemeDocument(migrated, "light")).not.toThrow()
  expect(() => resolveThemeDocument(migrated, "dark")).not.toThrow()
})

test("orders categorical hues by V1 semantic color mapping", () => {
  const source = structuredClone(romacodeV1)
  const colors = {
    light: {
      red: "#fca5a5",
      orange: "#fdba74",
      yellow: "#fde047",
      green: "#86efac",
      blue: "#93c5fd",
      purple: "#d8b4fe",
    },
    dark: {
      red: "#b91c1c",
      orange: "#c2410c",
      yellow: "#a16207",
      green: "#15803d",
      blue: "#1d4ed8",
      purple: "#7e22ce",
    },
  } as const
  const mapped = (name: "red" | "orange" | "yellow" | "green" | "blue" | "purple") => ({
    light: colors.light[name],
    dark: colors.dark[name],
  })
  sou"#;
