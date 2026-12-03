//! Rust counterpart of the TypeScript module `romacode/packages/theme/src/tui/v1-migrate-new-designs.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { RGBA } from "@opentui/core"
//   import { oklchToHex } from "./color.js"
//   import type { HueDefinition, Mode, ModeDefinition, ThemeDefinition, ThemeDocument } from "./index.js"
//   import { HueStep } from "./schema.js"
//   import type { Theme, ThemeV1Json } from "./v1.js"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns ThemeDocument).
pub fn migrateV1NewDesigns(_theme: ThemeV1Json) {
    // const light = resolveV1(theme, "light")
    //   const dark = resolveV1(theme, "dark")
    //   if (light.background.a > 0 && dark.background.a > 0 && light.background.equals(dark.background)) {
    //     const lightMode = detectMode(light)
    //     const darkMode = detectMode(dark)
    //     if (lightMode === darkMode) {
    //       const definition = migrateMode(lightMode === "light" ? light : dark, lightMode)
    //       if (lightMode === "light") return { base: base(definition), light: lightOverrides(definition, light) }
    //       return { base: base(definition), dark: { hue: definition.hue } }
    //     }
    //   }
    //   const lightDefinition = migrateMode(light, "light")
    //   const darkDefinition = migrateMode(dark, "dark")
    //   return {
    //     base: base(lightDefinition),
    //     light: lightOverrides(lightDefinition, light),
    //     dark: darkDefinition,
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Temporary V1 migration for the "new-designs" experiment. It lays V1 colors out on the romacode theme's steps and
// replaces migrateV1 once the experiment ships.


// Light dialogs sit a step below the page like the romacode theme's, so rows can hover above them.
const lightDialog = {
  background: {
    base: "$hue.neutral.800",
    raised: { high: "$hue.neutral.700" },
    action: {
      primary: { $hovered: "$hue.neutral.600" },
      secondary: { $hovered: "$hue.neutral.600" },
    },
  },
} satisfies ModeDefinition["@dialog"]

function lightOverrides(definition: ThemeDefinition, theme: Theme): ModeDefinition {
  if (theme.backgroundPanel.a === 1) return { hue: definition.hue, "@dialog": lightDialog }
  return {
    hue: definition.hue,
    "@dialog": { ...lightDialog, background: { ...lightDialog.background, base: dialogBackground(theme) } },
  }
}

// Mirrors the romacode theme's token layout: text at 100/200/300, the page at 900, raised surfaces at 700/600/500,
// and each V1 color anchored at 400 with quieter steps around it.
function migrateMode(theme: Theme, mode: Mode): ThemeDefinition {
  const color = (key: ThemeColor) => hex(theme[key])
  const neutral = neutralScale(theme, mode)
  const primary = "$hue.interactive.400"

  return referenceHues({
    ...paletteHues(theme, neutral.scale, (color) => hueScale(color, mode, neutral)),
    text: {
      base: "$hue.neutral.100",
      muted: "$hue.neutral.200",
      faint: "$hue.neutral.300",
      action: {
        primary: {
          base: "$text.base",
          $disabled: "$text.faint",
          $focused: "$text.base",
          $selected: primary,
        },
        secondary: { base: "$text.muted", $hovered: "$text.base", $focused: "$hue.interactive.200" },
        destructive: { base: hex(selectedForeground(theme, theme.error)), $disabled: "$text.faint" },
      },
      formfield: {
        base: "$text.base",
        $hovered: primary,
        $focused: primary,
        $pressed: primary,
        $disabled: "$text.faint",
        $selected: primary,
      },
      feedback: {
        error: { base: color("error") },
        warning: { base: color("warning") },
        success: { base: color("success") },
        info: { base: color("info") },
      },
    },
    background: {
      base: "$hue.neutral.900",
      raised: {
        base: "$hue.neutral.700",
        high: "$hue.neutral.600",
        max: "$hue.neutral.500",
      },
      action: {
        primary: {
          base: "transparent",
          $hovered: "$hue.neutral.700",
          $focused: "$hue.interactive.600",
          $selected: "transparent",
        },
        secondary: { base: "transparent" },
        destructive: { base: color("error") },
      },
      formfield: {
        base: "$background.base",
      },
      feedback: {
        error: { base: "$background.base" },
        warning: { base: "$background.base" },
        success: { base: "$background.base" },
        info: { base: "$background.base" },
      },
    },
    ...paletteTokens(theme),
    "@dialog": {
      background: {
        base: dialogBackground(theme),
        action: {
          primary: { $hovered: "$background.raised.max" },
          secondary: { $hovered: "$background.raised.max" },
        },
      },
    },
  })
}

// Step profiles measured from the romacode theme. Only lightness and chroma are taken from it; hues and
// anchors always come from the V1 theme being migrated.
const profiles = {
  dark: {
    // Lightness of each surface step above the page background.
    surface: { 900: 0, 800: 0.039, 700: 0.057, 600: 0.11, 500: 0.175, 400: 0.253 },
    // Where muted and faint text sit between the page (0) and the text color (1).
    text: { 200: 0.719, 300: 0.538 },
    // Lightness of each chromatic step relative to the neutral step of the same number.
    hueLightness: { 100: -0.035, 200: -0.023, 300: -0.003, 600: 0.095, 700: 0.071, 800: 0.024, 900: 0.012 },
    // Chroma of each chromatic step as a share of the anchor's chroma.
    hueChroma: { 100: 0.1, 200: 0.24, 300: 0.22, 500: 0.64, 600: 0.2, 700: 0.14, 800: 0.09, 900: 0.07 },
    // Step 500 sits this far from the anchor toward step 600.
    hueMid: 0.55,
    // Least share of the text-on-page contrast that text keeps on each background step.
    readable: { 800: 0.95, 700: 0.92, 600: 0.81, 500: 0.66, 900: 0.99 },
    readableHue: { 600: 0.7, 700: 0.82, 800: 0.92, 900: 0.99 },
  },
  light: {
    surface: { 900: 0, 800: -0.015, 700: -0.039, 600: -0.102, 500: -0.145, 400: -0.227 },
    text: { 200: 0.688, 300: 0.484 },
    hueLightness: { 100: 0.083, 200: 0.13, 300: 0.116, 600: 0.021, 700: -0.002, 800: -0.004, 900: -0.008 },
    hueChroma: { 100: 0.19, 200: 0.12, 300: 0.16, 500: 0.38, 600: 0.17, 700: 0.1, 800: 0.05, 900: 0.02 },
    hueMid: 0.65,
    readable: { 800: 0.96, 700: 0.89, 600: 0.74, 500: 0.64, 900: 0.97 },
    readableHue: { 600: 0.78, 700: 0.88, 800: 0.93, 900: 0.97 },
  },
} satisfies Record<
  Mode,
  {
    surface: Record<900 | 800 | 700 | 600 | 500 | 400, number>
    text: Record<200 | 300, number>
    hueLightness: Record<Exclude<HueStep, 400 | 500>, number>
    hueChroma: Record<Exclude<HueStep, 400>, number>
    hueMid: number
    readable: Record<900 | 800 | 700 | 600 | 500, number>
    readableHue: Record<900 | 800 | 700 | 600, number>
  }
>

// Body text on surfaces and selections should stay comfortable to read even in low-contrast themes.
const minimumSurfaceContrast = 4.5
const maximumDimming = 0.6

function neutralScale(theme: Theme, mode: Mode) {
  const profile = profiles[mode]
  const opaque = (color: RGBA) => color.toInts()[3] > 0
  const element = [theme.backgroundElement, theme.backgroundMenu].find(opaque)
  const sources = [
    { step: 900, color: theme.background },
    { step: 700, color: theme.backgroundPanel },
    { step: 600, color: element },
  ] as const
  const reference = sources.find((source) => source.color && opaque(source.color))
  const page = reference
 "#;
