//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/theme.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { RGBA, SyntaxStyle, type CliRenderer, type ColorInput, type TerminalColors } from "@opentui/core"
//   import { generateSyntax, resolveThemeDocument, themeModes, type ResolvedTheme } from "@romacode/theme/tui"
//   import { allThemes, getRomacodeTheme, isThemeSource, parseTheme, type ThemeDocumentSource } from "../theme"
//   import { ansiToRgba } from "../theme/color"
//   import { discoverThemes } from "../theme/discovery"
//   import { generateSystem, terminalMode } from "../theme/system"
//   import { configDirectories } from "../util/config-directories"
//   import { dedupeWith } from "effect/Array"
//   import type { EntryKind, RunTuiConfig } from "./types"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type RunEntryTheme = String /* Record<EntryKind, Tone> */; // original: type RunEntryTheme = Record<EntryKind, Tone>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunSplashTheme {
    pub left: ColorInput,
    pub right: ColorInput,
    pub leftShadow: ColorInput,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunFooterTheme {
    pub actionSecondaryText: ColorInput,
    pub actionFocusedBg: ColorInput,
    pub actionFocusedText: ColorInput,
    pub formfieldText: ColorInput,
    pub formfieldFocusedBg: ColorInput,
    pub formfieldFocusedText: ColorInput,
    pub selection: ColorInput,
    pub running: ColorInput,
    pub question: ColorInput,
    pub success: ColorInput,
    pub link: ColorInput,
    pub categorical: Vec<ColorInput>,
    pub warning: ColorInput,
    pub error: ColorInput,
    pub muted: ColorInput,
    pub text: ColorInput,
    pub shade: ColorInput,
    pub surface: ColorInput,
    pub pane: ColorInput,
    pub border: ColorInput,
    pub line: ColorInput,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunBlockTheme {
    pub text: ColorInput,
    pub muted: ColorInput,
    pub faint: ColorInput,
    pub warning: ColorInput,
    pub syntax: Option<SyntaxStyle>,
    pub diffRemoved: ColorInput,
    pub diffAddedBg: ColorInput,
    pub diffRemovedBg: ColorInput,
    pub diffContextBg: ColorInput,
    pub diffHighlightAdded: ColorInput,
    pub diffHighlightRemoved: ColorInput,
    pub diffLineNumber: ColorInput,
    pub diffAddedLineNumberBg: ColorInput,
    pub diffRemovedLineNumberBg: ColorInput,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunTheme {
    pub background: ColorInput,
    pub footer: RunFooterTheme,
    pub entry: RunEntryTheme,
    pub splash: RunSplashTheme,
    pub block: RunBlockTheme,
}
pub const transparent_SOURCE: &str = r#"RGBA.fromValues(0, 0, 0, 0)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const RUN_THEME_FALLBACK_SOURCE: &str = r#"map(
  resolveThemeDocument(parseTheme(getRomacodeTheme()), "dark"),
  ansiPalette,
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const RUN_THEME_FALLBACK_LIGHT_SOURCE: &str = r#"map(
  resolveThemeDocument(parseTheme(getRomacodeTheme()), "light"),
  ansiPalette,
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const RUN_THEME_MONO_SOURCE: &str = r#"monoTheme("dark")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (async in the original, returns Promise<RunTheme>).
pub fn resolveRunTheme(_renderer: CliRenderer, _config: String /* RunTuiConfig["theme"] */, _mono___false: String) {
    // if (mono) {
    //     const mode = renderer.themeMode ?? (await renderer.waitForThemeMode(300)) ?? config?.mode
    //     return mode === "light" ? RUN_THEME_MONO_LIGHT : RUN_THEME_MONO
    //   }
    //
    //   const detected = await renderer.getPalette({ size: 256 }).catch(() => undefined)
    //   // A transient OSC timeout must not remap immutable scrollback against an unrelated ANSI palette.
    //   const colors =
    //     (detected?.defaultBackground ?? detected?.palette[0]) && (detected?.defaultForeground ?? detected?.palette[7])
    //       ? detected
    //       : palettes.get(renderer)
    //   if (colors) palettes.set(renderer, colors)
    //   // Mini stays transparent: fresh OSC 11 wins, but cached colors must not override a new renderer mode.
    //   const mode =
    //     (detected && terminalMode(detected)) ??
    //     renderer.themeMode ??
    //     (colors && terminalMode(colors)) ??
    //     (config?.mode === "light" ? "light" : "dark")
    //   const name = config?.name ?? "romacode"
    //   if (name === "system" && !colors) {
    //     return mode === "light" ? RUN_THEME_FALLBACK_LIGHT : RUN_THEME_FALLBACK
    //   }
    //
    //   const resolved = await themeSource(name, colors, mode)
    //     .then((source) => {
    //       const document = parseTheme(source, name)
    //       // Mini keeps the terminal background, so the opposite theme mode is not a safe fallback.
    //       if (themeModes(document).includes(mode)) return resolveThemeDocument(document, mode)
    //     })
    //     .catch(() => undefined)
    //   const theme = resolved ?? resolveThemeDocument(parseTheme(getRomacodeTheme()), mode)
    //   const indexed = colors
    //     ? ansiPalette.map((color, index) => (colors.palette[index] ? RGBA.fromIndex(index, colors.palette[index]!) : color))
    //     : ansiPalette
    //   return {
    //     ...map(
    //       theme,
    //       indexed,
    //       renderer.isDestroyed ? undefined : generateSyntax(theme, renderer.nativeScene),
    //       name === "system" && resolved !== undefined,
    //     ),
    //     background: RGBA.defaultBackground(colors?.defaultBackground ?? theme.background.base),
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Tone = {
  body: ColorInput
  start?: ColorInput
}

const ansiPalette = Array.from({ length: 256 }, (_, index) => RGBA.fromIndex(index, ansiToRgba(index)))
const palettes = new WeakMap<CliRenderer, TerminalColors>()

function srgbToLinear(value: number): number {
  return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4
}

function oklab(color: RGBA) {
  const r = srgbToLinear(color.r)
  const g = srgbToLinear(color.g)
  const b = srgbToLinear(color.b)
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b)
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b)
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b)
  return {
    l: 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    a: 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    b: 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
  }
}

function nearestIndexed(indexed: RGBA[], color: RGBA): RGBA {
  const target = oklab(color)
  const hit = indexed.reduce(
    (best, item) => {
      const sample = oklab(item)
      const dl = sample.l - target.l
      const da = sample.a - target.a
      const db = sample.b - target.b
      const dist = dl * dl * 2 + da * da + db * db
      return dist >= best.dist ? best : { dist, item }
    },
    { dist: Number.POSITIVE_INFINITY, item: indexed[0]! },
  )
  return RGBA.clone(hit.item)
}

function map(
  theme: ResolvedTheme,
  indexed: RGBA[],
  syntax?: SyntaxStyle,
  system = false,
): RunTheme {
  // V1 system migration serializes colors; restore terminal defaults before quantizing scrollback.
  const exact = (color: RGBA) => {
    if (system && color.equals(theme.text.base)) return RGBA.defaultForeground(color)
    if (system && color.equals(theme.background.base)) return RGBA.defaultBackground(color)
    return color
  }
  const scrollback = (color: RGBA) => {
    const value = exact(color)
    return value.a === 0 || value.intent !== "rgb" ? value : nearestIndexed(indexed, value)
  }
  syntax?.getAllStyles().forEach((style, name) => {
    syntax.registerStyle(name, {
      ...style,
      fg: style.fg && scrollback(style.fg),
      bg: style.bg && scrollback(style.bg),
    })
  })

  return {
    background: RGBA.defaultBackground(theme.background.base),
    footer: {
      actionSecondaryText: exact(theme.text.action.secondary.base),
      actionFocusedBg: exact(theme.background.action.primary.focused),
      actionFocusedText: exact(theme.text.action.primary.focused),
      formfieldText: exact(theme.text.formfield.base),
      formfieldFocusedBg: exact(theme.background.formfield.focused),
      formfieldFocusedText: exact(theme.text.formfield.focused),
      selection: exact(theme.text.formfield.selected),
      running: exact(theme.hue.interactive[400]),
      question: exact(theme.hue.accent[400]),
      permission: exact(theme.hue.accent[400]),
      success: exact(theme.text.feedback.success.base),
      link: exact(theme.markdown.link),
      categorical: dedupeWith(
        theme.categorical.map((scale) => exact(scale[400])),
        (a, b) => a.equals(b),
      ),
      warning: exact(theme.text.feedback.warning.base),
      error: exact(theme.text.feedback.error.base),
      muted: exact(theme.text.muted),
      text: exact(theme.text.base),
      shade: exact(theme.background.raised.base),
      surface: exact(theme.background.raised.base),
      pane: exact(theme.background.raised.high),
      border: exact(theme.border.base),
      line: exact(theme.background.raised.high),
    },
    entry: {
      system: { body: scrollback(theme.text.muted) },
      user: { body: scrollback(theme.text.base) },
      assistant: { body: scrollback(theme.markdown.text) },
      reasoning: { body: scrollback(theme.text.muted) },
      tool: { body: scrollback(theme.text.muted), start: scrollback(theme.text.muted) },
      error: { body: scrollback(theme.text.feedback.error.base) },
    },
    splash: {
      left: nearestIndexed(indexed, theme.text.muted),
      right: nearestIndexed(indexed, theme.text.base),
      leftShadow: nearestIndexed(indexed, theme.background.raised.base),
    },
    block: {
      text: scrollback(theme.text.base),
      muted: scrollback(theme.text.muted),
      faint: scrollback(theme.text.faint),
      warning: scrollback(theme.text.feedback.warning.base),
      syntax,
      diffRemoved: scrollback(theme.diff.text.removed),
      diffAddedBg: scrollback(theme.diff.background.added),
      diffRemovedBg: scrollback(theme.diff.background.removed),
      diffContextBg: scrollback(theme.diff.background.context),
      diffHighlightAdded: scrollback(theme.diff.highlight.added),
      diffHighlightRemoved: scrollback(theme.diff.highlight.removed),
      diffLineNumber: scrollback(theme.diff.lineNumber.text),
      diffAddedLineNumberBg: scrollback(theme.diff.lineNumber.background.added),
      diffRemovedLineNumberBg: scrollback(theme.diff.lineNumber.background.removed),
    },
  }
}

function monoTheme(mode: "dark" | "light"): RunTheme {
  const foreground = RGBA.defaultForeground(mode === "light" ? "#000000" : "#ffffff")
  const background = RGBA.defaultBackground(mode === "light" ? "#ffffff" : "#000000")
  return {
    background,
    footer: {
      actionSecondaryText: foreground,
      actionFocusedBg: background,
      actionFocusedText: foreground,
      formfieldText: foreground,
      formfieldFocusedBg: background,
      formfieldFocusedText: foreground,
      selection: foreground,
      running: foreground,
      question: foreground,
      permission: foreground,
      success: foreground,
      link: foreground,
      categorical: [foreground],
      warning: foreground,
      error: foreground,
      muted: foreground,
      text: foreground,
      shade: background,
      surface: background,
      pane: background,
      border: foreground,
      line: background,
    },
    entry: {
      system: { body: foreground },
      user: { body:"#;
