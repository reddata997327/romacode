//! Rust counterpart of the TypeScript module `romacode/packages/theme/src/tui/v1-migrate.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { RGBA } from "@opentui/core"
//   import { oklchToHex, rgbToOklch } from "./color.js"
//   import type { BaseThemeDefinition, HueDefinition, Mode, ThemeDefinition, ThemeDocument } from "./index.js"
//   import { HueStep } from "./schema.js"
//   import type { Theme, ThemeV1Json } from "./v1.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ThemeColor = String /* Exclude<keyof Theme, "thinkingOpacity" | "_hasSelectedListItemText"> */; // original: type ThemeColor = Exclude<keyof Theme, "thinkingOpacity" | "_hasSelectedListItemText">
pub const chromaticHues: Vec<&str> = vec!["red", "orange", "yellow", "green", "cyan", "blue", "purple"];
pub const categoricalTokens: Vec<&str> = vec!["secondary", "accent", "success", "warning", "primary", "error", "info"];
// Original TypeScript signature (returns ThemeDocument).
pub fn migrateV1(_theme: ThemeV1Json) {
    // const light = resolveV1(theme, "light")
    //   const dark = resolveV1(theme, "dark")
    //   if (light.background.a > 0 && dark.background.a > 0 && light.background.equals(dark.background)) {
    //     const lightMode = detectMode(light)
    //     const darkMode = detectMode(dark)
    //     if (lightMode === darkMode) {
    //       const definition = migrateMode(lightMode === "light" ? light : dark, lightMode)
    //       if (lightMode === "light") return { base: base(definition), light: { hue: definition.hue } }
    //       return { base: base(definition), dark: { hue: definition.hue } }
    //     }
    //   }
    //   const lightDefinition = migrateMode(light, "light")
    //   const darkDefinition = migrateMode(dark, "dark")
    //   return {
    //     base: base(lightDefinition),
    //     light: { hue: lightDefinition.hue },
    //     dark: darkDefinition,
    //   }
}
// Original TypeScript signature (returns BaseThemeDefinition).
pub fn base(_definition: ThemeDefinition) {
    // const { hue: _, ...base } = definition
    //   return base
}
// Original TypeScript signature (returns Mode).
pub fn detectMode(_theme: Theme) {
    // return luminance(theme.text) > luminance(theme.background) ? "dark" : "light"
}
pub fn dialogBackground(_theme: Theme) {
    // if (theme.backgroundPanel.a === 1) return "$background.raised.base"
    //   const visible = [theme.backgroundPanel, theme.backgroundMenu, theme.backgroundElement, theme.background].find(
    //     (color) => color.a > 0,
    //   )
    //   if (!visible) return luminance(theme.text) > 0.5 ? "#000000" : "#ffffff"
    //   const [red, green, blue] = visible.toInts()
    //   return hexInts(red, green, blue, 255)
}
// Original TypeScript signature (returns ThemeDefinition).
pub fn referenceHues(_theme: ThemeDefinition) {
    // const definitions = theme.hue as Record<string, string | Partial<Record<HueStep, string>>> | undefined
    //   if (!definitions) return theme
    //   const scales = new Map<string, Partial<Record<HueStep, string>>>()
    //
    //   function resolve(name: string, chain: string[] = []): Partial<Record<HueStep, string>> | undefined {
    //     const cached = scales.get(name)
    //     if (cached) return cached
    //     if (chain.includes(name)) return
    //     const value = definitions?.[name]
    //     if (!value) return
    //     if (typeof value !== "string") {
    //       scales.set(name, value)
    //       return value
    //     }
    //     const target = /^\$hue\.([^.]+)$/.exec(value)?.[1]
    //     if (!target) return
    //     const scale = resolve(target, [...chain, name])
    //     if (scale) scales.set(name, scale)
    //     return scale
    //   }
    //
    //   const references = new Map<string, string>()
    //   const index = (name: string, overwrite: boolean) => {
    //     const scale = resolve(name)
    //     if (!scale) return
    //     HueStep.literals.forEach((step) => {
    //       const color = scale[step]
    //       if (!color || (!overwrite && references.has(color.toLowerCase()))) return
    //       references.set(color.toLowerCase(), `$hue.${name}.${step}`)
    //     })
    //   }
    //   chromaticHues.forEach((name) => index(name, false))
    //   index("gray", false)
    //   index("accent", true)
    //   index("interactive", true)
    //   index("neutral", true)
    //
    //   function replace(value: unknown): unknown {
    //     if (typeof value === "string") return references.get(value.toLowerCase()) ?? value
    //     if (!value || typeof value !== "object" || Array.isArray(value)) return value
    //     return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, replace(item)]))
    //   }
    //
    //   return Object.fromEntries(
    //     Object.entries(theme).map(([key, value]) => [key, key === "hue" || key === "categorical" ? value : replace(value)]),
    //   ) as ThemeDefinition
}
pub fn inferHues(_theme: Theme) {
    // const colors: readonly [V1HueToken, RGBA][] = [
    //     ["accent", theme.accent],
    //     ["success", theme.success],
    //     ["warning", theme.warning],
    //     ["primary", theme.primary],
    //     ["error", theme.error],
    //     ["info", theme.info],
    //     ["secondary", theme.secondary],
    //   ]
    //   const inferred = colors.reduce<{
    //     byHue: Partial<Record<ChromaticHue, { color: RGBA; distance: number }>>
    //     byToken: Partial<Record<V1HueToken, ChromaticHue>>
    //   }>(
    //     (result, [token, color]) => {
    //       const nearest = inferHue(color)
    //       if (!nearest) return result
    //       const current = result.byHue[nearest.name]
    //       return {
    //         byHue:
    //           current && current.distance <= nearest.distance
    //             ? result.byHue
    //             : { ...result.byHue, [nearest.name]: { color, distance: nearest.distance } },
    //         byToken: { ...result.byToken, [token]: nearest.name },
    //       }
    //     },
    //     { byHue: {}, byToken: {} },
    //   )
    //   return (
    //     [
    //       ["accent", theme.accent],
    //       ["primary", theme.primary],
    //     ] as const
    //   ).reduce((result, [token, color]) => {
    //     const nearest = inferHue(color)
    //     if (!nearest) return result
    //     return {
    //       byHue: { ...result.byHue, [nearest.name]: { color, distance: nearest.distance } },
    //       byToken: { ...result.byToken, [token]: nearest.name },
    //     }
    //   }, inferred)
}
// Original TypeScript signature (returns Theme).
pub fn resolveV1(_theme: ThemeV1Json, _mode: String /* "dark" | "light" */) {
    // const defs = theme.defs ?? {}
    //
    //   function resolveColor(value: unknown, chain: string[] = []): RGBA {
    //     if (value instanceof RGBA) return value
    //     if (typeof value === "string") {
    //       if (value === "transparent" || value === "none") return RGBA.fromInts(0, 0, 0, 0)
    //       if (value.startsWith("#")) return RGBA.fromHex(value)
    //       if (chain.includes(value)) throw new Error(`Circular color reference: ${[...chain, value].join(" -> ")}`)
    //       const next = defs[value] ?? theme.theme[value as ThemeColor]
    //       if (next === undefined) throw new Error(`Color reference "${value}" not found in defs or theme`)
    //       return resolveColor(next, [...chain, value])
    //     }
    //     if (typeof value === "number") return ansi(value)
    //     if (!value || typeof value !== "object" || !(mode in value)) throw new Error("Invalid V1 theme color")
    //     return resolveColor((value as Record<"dark" | "light", unknown>)[mode], chain)
    //   }
    //
    //   const resolved = Object.fromEntries(
    //     Object.entries(theme.theme)
    //       .filter(([key]) => key !== "selectedListItemText" && key !== "backgroundMenu" && key !== "thinkingOpacity")
    //       .map(([key, value]) => [key, resolveColor(value)]),
    //   ) as Partial<Record<ThemeColor, RGBA>>
    //   const hasSelectedListItemText = theme.theme.selectedListItemText !== undefined
    //   resolved.selectedListItemText = hasSelectedListItemText
    //     ? resolveColor(theme.theme.selectedListItemText)
    //     : resolved.background
    //   resolved.backgroundMenu = theme.theme.backgroundMenu
    //     ? resolveColor(theme.theme.backgroundMenu)
    //     : resolved.backgroundElement
    //
    //   return {
    //     ...resolved,
    //     _hasSelectedListItemText: hasSelectedListItemText,
    //     thinkingOpacity: theme.theme.thinkingOpacity ?? 0.6,
    //   } as Theme
}
pub fn selectedForeground(_theme: Theme, _background: RGBA) {
    // if (theme._hasSelectedListItemText) return theme.selectedListItemText
    //   if (theme.background.a !== 0) return theme.background
    //   return 0.299 * background.r + 0.587 * background.g + 0.114 * background.b > 0.5
    //     ? RGBA.fromInts(0, 0, 0)
    //     : RGBA.fromInts(255, 255, 255)
}
pub fn toOklch(_color: RGBA) {
    // const [red, green, blue] = color.toInts()
    //   return rgbToOklch(red / 255, green / 255, blue / 255)
}
pub fn hex(_color: RGBA) {
    // return hexInts(...color.toInts())
}
pub fn byte(_value: f64) {
    // return value.toString(16).padStart(2, "0")
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type ChromaticHue = "red" | "orange" | "yellow" | "green" | "cyan" | "blue" | "purple"
type V1HueToken = "secondary" | "accent" | "success" | "warning" | "primary" | "error" | "info"

const minimumChroma = 0.03
const lightThreshold = 0.6
// Canonical swatches copied from the original default-theme classifier keep V1 migration self-contained.
const hueReferences = {
  light: {
    red: "#fca5a5",
    orange: "#fdba74",
    yellow: "#fde047",
    green: "#86efac",
    cyan: "#67e8f9",
    blue: "#93c5fd",
    purple: "#d8b4fe",
  },
  dark: {
    red: "#b91c1c",
    orange: "#c2410c",
    yellow: "#a16207",
    green: "#15803d",
    cyan: "#0e7490",
    blue: "#1d4ed8",
    purple: "#7e22ce",
  },
} satisfies Record<"light" | "dark", Record<ChromaticHue, string>>

const hueAngles = Object.fromEntries(
  Object.entries(hueReferences).map(([level, colors]) => [
    level,
    Object.fromEntries(Object.entries(colors).map(([name, color]) => [name, toOklch(RGBA.fromHex(color)).h])),
  ]),
) as Record<"light" | "dark", Record<ChromaticHue, number>>







function luminance(color: RGBA) {
  return 0.299 * color.r + 0.587 * color.g + 0.114 * color.b
}

function migrateMode(theme: Theme, mode: Mode): ThemeDefinition {
  const color = (key: ThemeColor) => hex(theme[key])
  const selected = hex(selectedForeground(theme, theme.primary))
  const destructive = hex(selectedForeground(theme, theme.error))
  const hues = inferHues(theme)
  const categorical = categoricalTokens.flatMap((token) => {
    const hue = hues.byToken[token]
    return hue ? [hue] : []
  })
  const uniqueCategorical = categorical.filter((hue, index) => categorical.indexOf(hue) === index)
  const text = "$hue.neutral.200"
  const textMuted = "$hue.neutral.400"
  const primary = "$hue.interactive.200"
  const background = "$hue.neutral.800"
  const backgroundPanel = "$hue.neutral.700"
  const backgroundMenu = "$hue.neutral.600"
  const backgroundRaisedMax = "$hue.neutral.500"

  return referenceHues({
    hue: {
      gray: neutralScale(theme),
      ...Object.fromEntries(
        chromaticHues.flatMap((name) => {
          const match = hues.byHue[name]
          return match ? [[name, hueScale(match.color, mode)]] : []
        }),
      ),
      accent: hues.byToken.accent ? `$hue.${hues.byToken.accent}` : "$hue.gray",
      interactive: hues.byToken.primary ? `$hue.${hues.byToken.primary}` : "$hue.gray",
      neutral: "$hue.gray",
    } as HueDefinition,
    categorical: uniqueCategorical.length ? uniqueCategorical : ["neutral"],
    text: {
      base: text,
      muted: textMuted,
      action: {
        primary: {
          base: "$text.base",
          $disabled: textMuted,
          $focused: selected,
          $selected: primary,
        },
        secondary: { base: "$text.muted", $hovered: "$text.base" },
        destructive: { base: destructive, $disabled: textMuted },
      },
      formfield: {
        base: text,
        $hovered: primary,
        $focused: primary,
        $pressed: primary,
        $disabled: textMuted,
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
      base: background,
      raised: {
        base: backgroundPanel,
        high: backgroundMenu,
        max: backgroundRaisedMax,
      },
      action: {
        primary: { base: "transparent", $hovered: backgroundPanel, $focused: primary, $selected: "transparent" },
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
    border: { base: color("border") },
    scrollbar: { base: color("borderActive") },
    diff: {
      text: {
        added: color("diffAdded"),
        removed: color("diffRemoved"),
        context: color("diffContext"),
        hunkHeader: color("diffHunkHeader"),
      },
      background: {
        added: color("diffAddedBg"),
        removed: color("diffRemovedBg"),
        context: color("diffContextBg"),
      },
      highlight: { added: color("diffHighlightAdded"), removed: color("diffHighlightRemoved") },
      lineNumber: {
        text: color("diffLineNumber"),
        background: {
          added: color("diffAddedLineNumberBg"),
          removed: color("diffRemovedLineNumberBg"),
        },
      },
    },
    syntax: {
      comment: color("syntaxComment"),
      keyword: color("syntaxKeyword"),
      function: color("syntaxFunction"),
      variable: color("syntaxVariable"),
      string: color("syntaxString"),
      number: color("syntaxNumber"),
      type: color("syntaxType"),
      operator: color("syntaxOperator"),
      punctuation: color("syntaxPunctuation"),
    },
    markdown: {
      text: color("markdownText"),
      heading: color("markdownHeading"),
      link: color("markdownLink"),
      linkText: color("markdownLinkText"),
      code: color("markdownCode"),
      blockQuote: color("markdownBlockQuote"),
      emphasis: color("markdownEmph"),
      strong: color("markdownStrong"),
      horizontalRule: color("markdownHorizontalRule"),
      listItem: color("markdownListItem"),
      listEnumeration: color("markdownListEnumeration"),
      image: color("markdownImage"),
      imageText: color("markdownImageText"),
      codeBlock: color("markdownCodeBlock"),
    },
    "@dialog": {
      background: {
        base: dialogBackground(theme),
        action: { primary: { $hovered: "$background.raised.high" } },
      },
    },
  })
}

// Dialogs float over the session, so a see-through panel would let the content underneath show through them.
// Fall back to the first vi"#;
