//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/theme/v2/select.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { selectTheme, selectThemeMode, supportsThemeMode, themeModes } from "@romacode/theme/tui"
//   import { getRomacodeClassicTheme } from "../../../src/theme"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"test("selects complete light and dark themes independently", () => {
  const light = selectTheme(getRomacodeClassicTheme(), "light")
  const dark = selectTheme(getRomacodeClassicTheme(), "dark")
  expect(selectTheme(getRomacodeClassicTheme())).toEqual(light)
  expect(light.hue).toEqual(getRomacodeClassicTheme().light.hue)
  expect(dark.text).toEqual(getRomacodeClassicTheme().base.text)
  expect(dark.hue).toEqual(getRomacodeClassicTheme().dark.hue)
  expect(selectThemeMode(getRomacodeClassicTheme(), "dark")).toEqual({ theme: dark, mode: "dark" })
})

test("selects the available mode when the requested mode is missing", () => {
  const lightOnly = { base: getRomacodeClassicTheme().base, light: getRomacodeClassicTheme().light } as const
  const darkOnly = { base: getRomacodeClassicTheme().base, dark: getRomacodeClassicTheme().dark } as const

  expect(themeModes(lightOnly)).toEqual(["light"])
  expect(themeModes(darkOnly)).toEqual(["dark"])
  expect(supportsThemeMode(lightOnly, "light")).toBeTrue()
  expect(supportsThemeMode(lightOnly, "dark")).toBeFalse()
  expect(selectThemeMode(lightOnly, "dark")).toEqual({ theme: selectTheme(getRomacodeClassicTheme(), "light"), mode: "light" })
  expect(selectThemeMode(darkOnly, "light")).toEqual({ theme: selectTheme(getRomacodeClassicTheme(), "dark"), mode: "dark" })
})"#;
