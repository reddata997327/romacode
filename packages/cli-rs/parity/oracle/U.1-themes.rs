//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/oracle/U.1-themes.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { resolveThemeDocument, themeModes, type ResolvedTheme } from "../../../theme/src/tui/index.ts"
//   import { allThemes, parseTheme, type ThemeDocumentSource } from "../../../tui/src/theme/index.ts"
//   import { generateSystem, terminalMode } from "../../../tui/src/theme/system.ts"
//   import { records } from "../lib/records"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// P-ORACLE for U.1: resolves every built-in theme in every mode it supports, the generated `system` theme over a few
// terminal palettes, the V1 built-ins and the `system` theme again as mini parses them, and a few broken custom themes,
// through the TypeScript TUI's own functions. Writes parity/fixtures/U.1/tokens.json;
// crates/ui/tests/all/theme_oracle.rs resolves the same inputs in Rust and compares.
//
// Colors are packed as 8 hex digits (rrggbbaa) in the order of `paths` (tokens) and `hues` (one 9-step scale per
// named hue), so the fixture stays small. The Rust test unpacks them and reports mismatches by path.




const output = new URL("../fixtures/U.1/tokens.json", import.meta.url).pathname
const sections = ["text", "background", "border", "scrollbar", "diff", "find", "syntax", "markdown"] as const

type Color = { toInts(): [number, number, number, number] }
type TerminalColors = Parameters<typeof generateSystem>[0]

const pack = (color: Color) =>
  color
    .toInts()
    .map((value) => value.toString(16).padStart(2, "0"))
    .join("")

function flatten(value: unknown, prefix: string): [string, Color][] {
  if (isColor(value)) return [[prefix, value]]
  if (typeof value !== "object" || value === null) return []
  return Object.entries(value).flatMap(([key, item]) => flatten(item, `${prefix}.${key}`))
}

function isColor(value: unknown): value is Color {
  return typeof value === "object" && value !== null && typeof (value as Color).toInts === "function"
}

// Key order differs between documents, so tokens are listed by sorted path.
const paths = sections
  .flatMap((section) =>
    flatten(resolveThemeDocument(parseTheme(allThemes().romacode, "romacode"), "dark")[section], section),
  )
  .map(([path]) => path)
  .sort()

function tokens(theme: ResolvedTheme): [string, Color][] {
  const found = new Map(sections.flatMap((section) => flatten(theme[section], section)))
  if (found.size !== paths.length) throw new Error(`theme has ${found.size} tokens, expected ${paths.length}`)
  return paths.map((path) => {
    const color = found.get(path)
    if (!color) throw new Error(`theme is missing token ${path}`)
    return [path, color]
  })
}

function entry(theme: ResolvedTheme, modes: readonly string[]) {
  const packed = (view: ResolvedTheme) =>
    tokens(view)
      .map(([, color]) => pack(color))
      .join("")
  return {
    modes,
    hues: Object.keys(theme.hue),
    hue: Object.values(theme.hue)
      .flatMap((scale) => Object.values(scale).map(pack))
      .join(""),
    categorical: theme.categorical.flatMap((scale) => Object.values(scale).map(pack)).join(""),
    base: packed(theme),
    dialog: packed(theme.surface("dialog")),
    footer: packed(theme.surface("dialog.footer")),
    // Results of decrease() and increase() for each token, the hue-step shifts components use.
    decrease: tokens(theme)
      .map(([, color]) => pack(theme.decrease(color as never)))
      .join(""),
    increase: tokens(theme)
      .map(([, color]) => pack(theme.increase(color as never, 2)))
      .join(""),
  }
}

// The Rust client implements the TUI under the `new-designs` experiment only, so every theme parses that way.
const parse = (source: ThemeDocumentSource, name: string) => parseTheme(source, name, { newDesigns: true })

function load(source: ThemeDocumentSource, name: string, mode: "dark" | "light") {
  const document = parse(source, name)
  const modes = themeModes(document)
  return entry(resolveThemeDocument(document, mode), modes)
}

const builtins: Record<string, ReturnType<typeof entry>> = {}
const sources = Object.entries(allThemes()).filter(([name]) => name !== "system")
for (const [name, source] of sources) {
  for (const mode of themeModes(parse(source, name))) builtins[`${name}/${mode}`] = load(source, name, mode)
}

// Palettes for the generated system theme: dark and light defaults, pure black and white (the gray-scale special
// cases), a palette without default colors, and one with missing entries that fall back to ANSI colors.
const ansi = ["#1d1f21", "#cc6666", "#b5bd68", "#f0c674", "#81a2be", "#b294bb", "#8abeb7", "#c5c8c6"]
const bright = ["#666666", "#d54e53", "#b9ca4a", "#e7c547", "#7aa6da", "#c397d8", "#70c0b1", "#eaeaea"]
const palettes: Record<string, Partial<TerminalColors> & { palette: (string | null)[] }> = {
  dark: { palette: [...ansi, ...bright], defaultBackground: "#1d1f21", defaultForeground: "#c5c8c6" },
  light: { palette: [...ansi, ...bright], defaultBackground: "#fdf6e3", defaultForeground: "#586e75" },
  black: { palette: [...ansi, ...bright], defaultBackground: "#000000", defaultForeground: "#ffffff" },
  white: { palette: [...ansi, ...bright], defaultBackground: "#ffffff", defaultForeground: "#000000" },
  palette: { palette: [...ansi, ...bright], defaultBackground: null, defaultForeground: null },
  sparse: { palette: ["#202020", null, "#40a040", null, null, null, "#40a0a0", "#d0d0d0"], defaultBackground: "#202020" },
}
const system: Record<string, ReturnType<typeof entry> & { terminal: string | null }> = {}
for (const [name, palette] of Object.entries(palettes)) {
  const colors = palette as TerminalColors
  for (const mode of ["dark", "light"] as const) {
    system[`${name}/${mode}`] = { ...load(generateSystem(colors, mode), "system", mode), terminal: terminalMode(colors) ?? null }
  }
}

// Mini parses without the experiment (`resolveRunTheme` in packages/tui/src/mini/theme.ts), so V1 themes take
// migrateV1. Its views keep the tokens mini reads: the hues and the base surface.
const mini: Record<string, Pick<ReturnType<typeof entry>, "modes" | "hues" | "hue" | "categorical" | "base">> = {}
const miniView = (source: ThemeDocumentSource, name: string, mode: "dark" | "light") => {
  const document = parseTheme(source, name)
  const view = entry(resolveThemeDocument(document, mode), themeModes(document))
  return { modes: view.modes, hues: view.hues, hue: view.hue, categorical: view.categorical, base: view.base }
}
for (const [n"#;
