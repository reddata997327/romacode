//! Rust counterpart of the TypeScript module `romacode/services/site/src/lib/font-content.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { blocks } from "~/lib/markdown"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct GlyphsItem {
    pub o: String,
    pub p: String,
    pub e: String,
    pub n: String,
    pub c: String,
    pub d: String,
}

pub fn glyphs() -> Vec<GlyphsItem> {
    vec![
        GlyphsItem { o: "{\"shadow\": \"M18 30H6V18H18V30Z\", \"ink\": \"M18 12H6V30H18V12ZM24 36H0V6H24V36Z\"}", p: "{\"shadow\": \"M18 30H6V18H18V30Z\", \"ink\": \"M6 30H18V12H6V30ZM24 36H6V42H0V6H24V36Z\"}", e: "{\"shadow\": \"M24 24V30H6V24H24Z\", \"ink\": \"M24 24H6V30H24V36H0V6H24V24ZM6 18H18V12H6V18Z\"}", n: "{\"shadow\": \"M18 36H6V18H18V36Z\", \"ink\": \"M18 12H6V36H0V6H18V12ZM24 36H18V12H24V36Z\"}", c: "{\"shadow\": \"M24 30H6V18H24V30Z\", \"ink\": \"M24 12H6V30H24V36H0V6H24V12Z\"}", d: "{\"shadow\": \"M18 30H6V18H18V30Z\", \"ink\": \"M18 12H6V30H18V12ZM24 36H0V6H18V0H24V36Z\"}" },
    ]
}
pub type Letter = String /* keyof typeof glyphs */; // original: type Letter = keyof typeof glyphs
pub const letters_SOURCE: &str = r#"Object.keys(glyphs) as Letter[]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const isLetter_SOURCE: &str = r#"(value: string): value is Letter => Object.hasOwn(glyphs, value)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const modules_SOURCE: &str = r#"{
  o: ["....", "####", "#..#", "#++#", "#++#", "####", "...."],
  p: ["....", "####", "#..#", "#++#", "#++#", "####", "#..."],
  e: ["....", "####", "#..#", "####", "#+++", "####", "...."],
  n: ["....", "###.", "#..#", "#++#", "#++#", "#++#", "...."],
  c: ["....", "####", "#...", "#+++", "#+++", "####", "...."],
  d: ["...#", "####", "#..#", "#++#", "#++#", "####", "...."],
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GlyphNamesItem {
    pub o: String,
    pub p: String,
    pub e: String,
    pub n: String,
    pub c: String,
    pub d: String,
}

pub fn glyphNames() -> Vec<GlyphNamesItem> {
    vec![
        GlyphNamesItem { o: "Latin small letter o", p: "Latin small letter p", e: "Latin small letter e", n: "Latin small letter n", c: "Latin small letter c", d: "Latin small letter d" },
    ]
}
pub fn moduleCount(_letter: Letter, _tone: String /* "#" | "+" */) {
    // return modules[letter].join("").split(tone).length - 1
}
pub fn anchors(_letter: Letter) {
    // const points: [number, number][] = []
    //   const tokens = glyphs[letter].ink.match(/[MHVZ]|-?\d+/g) ?? []
    //   let x = 0
    //   let y = 0
    //   for (let index = 0; index < tokens.length; index++) {
    //     const token = tokens[index]
    //     if (token === "Z") continue
    //     if (token === "M") {
    //       x = Number(tokens[++index])
    //       y = Number(tokens[++index])
    //     }
    //     if (token === "H") x = Number(tokens[++index])
    //     if (token === "V") y = Number(tokens[++index])
    //     points.push([x, y])
    //   }
    //   return points.filter((point, index) => points.findIndex((p) => p[0] === point[0] && p[1] === point[1]) === index)
}
pub const words: Vec<&str> = vec!["dependence", "deepened", "depended", "conceded", "condoned", "romacode", "encoded", "decoded", "condone", "concede", "cocoon", "opened", "penned", "deepen", "depend", "decode", "encode", "coded", "ended", "nonce", "codon", "pence", "code", "open", "node", "done", "cone", "deep", "need", "noon", "neon", "pond", "once", "none", "coop", "cope", "dope", "nope", "deed", "peep", "pen", "pod", "den", "end", "one", "nod", "doc", "cod", "eon", "pop"];
pub const unitsPerModule: i64 = 120;
pub const cellToFont_SOURCE: &str = r#"(x: number, y: number) => [60 + x * 20, (36 - y) * 20] as const"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const unicode_SOURCE: &str = r#"(letter: Letter) => `U+${letter.charCodeAt(0).toString(16).toUpperCase().padStart(4, "0")}`"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn contours(_letter: Letter) {
    // return glyphs[letter].ink
    //     .split("M")
    //     .filter(Boolean)
    //     .map((part) => {
    //       const tokens = `M${part}`.match(/[MHVZ]|-?\d+/g) ?? []
    //       const points: [number, number][] = []
    //       let x = 0
    //       let y = 0
    //       for (let index = 0; index < tokens.length; index++) {
    //         const token = tokens[index]
    //         if (token === "M") {
    //           x = Number(tokens[++index])
    //           y = Number(tokens[++index])
    //         }
    //         if (token === "H") x = Number(tokens[++index])
    //         if (token === "V") y = Number(tokens[++index])
    //         if (token !== "Z") points.push([x, y])
    //       }
    //       // A closing segment back to the start repeats the first point.
    //       const last = points.at(-1)
    //       if (last && points.length > 1 && last[0] === points[0][0] && last[1] === points[0][1]) points.pop()
    //       return points
    //     })
}
pub fn cells(_letter: Letter, _tone: String /* "#" | "+" */) {
    // return modules[letter].flatMap((row, y) =>
    //     [...row].flatMap((cell, x) => (cell === tone ? [[x, y] as [number, number]] : [])),
    //   )
}
pub fn buildOrder(_letter: Letter) {
    // const ink = cells(letter, "#")
    //   const key = (cell: [number, number]) => `${cell[0]},${cell[1]}`
    //   const remaining = new Map(ink.map((cell) => [key(cell), cell]))
    //   const order: [number, number][] = []
    //   const queue: [number, number][] = []
    //   while (remaining.size || queue.length) {
    //     // A new stroke (the n's right stem only touches the rest at a corner) starts lowest-left.
    //     if (!queue.length) {
    //       const start = [...remaining.values()].sort((a, b) => b[1] - a[1] || a[0] - b[0])[0]
    //       remaining.delete(key(start))
    //       queue.push(start)
    //     }
    //     const cell = queue.shift()!
    //     order.push(cell)
    //     for (const [dx, dy] of [
    //       [0, -1],
    //       [1, 0],
    //       [0, 1],
    //       [-1, 0],
    //     ]) {
    //       const next = remaining.get(`${cell[0] + dx},${cell[1] + dy}`)
    //       if (!next) continue
    //       remaining.delete(key(next))
    //       queue.push(next)
    //     }
    //   }
    //   return order
    // }
    //
    // /** Share of the 28-module cell covered by ink. * /
    // export const coverage = (letter: Letter) => moduleCount(letter, "#") / 28
    //
    // /** White modules inside the x-height box (rows 1–5): the counters, shaded or not. * /
    // export const counterModules = (letter: Letter) => modules[letter].slice(1, 6).join("").replace(/#/g, "").length
    //
    // /** How closely the ink matches its own mirror image, 0–1. * /
    // export function symmetry(letter: Letter, axis: "vertical" | "horizontal") {
    //   const rows = modules[letter].slice(1, 6).map((row) => [...row].map((cell) => cell === "#"))
    //   const mirrored = axis === "vertical" ? rows.map((row) => [...row].reverse()) : [...rows].reverse()
    //   const total = rows.length * 4
    //   const same = rows.flatMap((row, y) => row.map((cell, x) => cell === mirrored[y][x])).filter(Boolean).length
    //   return same / total
    // }
    //
    // /** For each of the 28 positions, how many of the six glyphs put ink there. * /
    // export const heatmap = Array.from({ length: 7 }, (_, y) =>
    //   Array.from({ length: 4 }, (_, x) => letters.filter((letter) => modules[letter][y][x] === "#").length),
    // )
    //
    // /** Letter frequency across the word list. * /
    // export const letterFrequency = Object.fromEntries(
    //   letters.map((letter) => [letter, words.join("").split(letter).length - 1]),
    // ) as Record<Letter, number>
    //
    // /** How often each ordered pair of letters appears side by side in the word list. * /
    // export const bigrams = Object.fromEntries(
    //   letters.flatMap((a) =>
    //     letters.map((b) => [`${a}${b}`, words.reduce((sum, word) => sum + (word.split(`${a}${b}`).length - 1), 0)]),
    //   ),
    // ) as Record<string, number>
    // // ... (truncated 88 lines)
}
pub const coverage_SOURCE: &str = r#"(letter: Letter) => moduleCount(letter, "#") / 28"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const counterModules_SOURCE: &str = r#"(letter: Letter) => modules[letter].slice(1, 6).join("").replace(/#/g, "").length"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn symmetry(_letter: Letter, _axis: String /* "vertical" | "horizontal" */) {
    // const rows = modules[letter].slice(1, 6).map((row) => [...row].map((cell) => cell === "#"))
    //   const mirrored = axis === "vertical" ? rows.map((row) => [...row].reverse()) : [...rows].reverse()
    //   const total = rows.length * 4
    //   const same = rows.flatMap((row, y) => row.map((cell, x) => cell === mirrored[y][x])).filter(Boolean).length
    //   return same / total
}
pub const heatmap_SOURCE: &str = r#"Array.from({ length: 7 }, (_, y) =>
  Array.from({ length: 4 }, (_, x) => letters.filter((letter) => modules[letter][y][x] === "#").length),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const letterFrequency_SOURCE: &str = r#"Object.fromEntries(
  letters.map((letter) => [letter, words.join("").split(letter).length - 1]),
) as Record<Letter, number>"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const bigrams_SOURCE: &str = r#"Object.fromEntries(
  letters.flatMap((a) =>
    letters.map((b) => [`${a}${b}`, words.reduce((sum, word) => sum + (word.split(`${a}${b}`).length - 1), 0)]),
  ),
) as Record<string, number>"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const subAnagrams_SOURCE: &str = r#"words.filter((word) => {
  const pool = [..."romacode"]
  return [...word].every((char) => {
    const index = pool.indexOf(char)
    if (index === -1) return false
    pool.splice(index, 1)
    return true
  })
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const arrangements: i64 = 10080;
pub fn constructionPhases(_letter: Letter) {
    // const ink = moduleCount(letter, "#")
    //   const phases = [
    //     { id: "grid", label: "Grid", duration: 700 },
    //     { id: "metrics", label: "Metrics", duration: 500 },
    //     { id: "modules", label: "Modules", duration: ink * 90 + 200 },
    //     { id: "shade", label: "Shade", duration: 450 },
    //     { id: "outline", label: "Outline", duration: 800 },
    //     { id: "callouts", label: "Callouts", duration: 900 },
    //   ]
    //   let start = 0
    //   return phases.map((phase) => {
    //     const result = { ...phase, start, end: start + phase.duration }
    //     start = result.end - (phase.id === "grid" ? 250 : 80)
    //     return result
    //   })
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PerformanceItem {
    pub otf: String,
    pub gzip: String,
    pub brotli: String,
    pub glyphs: String,
    pub codePoints: String,
}

pub fn performance() -> Vec<PerformanceItem> {
    vec![
        PerformanceItem { otf: 49208, gzip: 19832, brotli: 11091, glyphs: 9, codePoints: 4149 },
    ]
}
pub const versions_SOURCE: &str = r#"[
  { version: "0.1", date: "2025-11-14", note: "The wordmark's outlines land in logo.tsx" },
  { version: "0.2", date: "2026-01-17", note: "The splash logo is redrawn on the same grid" },
  { version: "1.000", date: "—", note: "The typewriter at github.com/reddata997327/romacode/font" },
  { version: "1.001", date: "—", note: "Installable OTF with a per-visit substitution map" },
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const fontContent_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn fontMarkdown() {
    // const c = fontContent
    //   return blocks(
    //     `# ${c.title}`,
    //     c.description,
    //     ...[
    //       ["Specimen", c.cover.lead],
    //       ["Construction", c.construction.lead],
    //       ["Timeline", c.timeline.lead],
    //       ["Exploded view", c.exploded.lead],
    //       ["Glyph passports", c.passports.lead],
    //       ["Analysis", c.analysis.lead],
    //       ["Kerning", c.kerning.lead],
    //       ["Performance", c.performance.lead],
    //       ["Anagrams", c.anagrams.lead],
    //       ["Field", c.field.lead],
    //       ["Loupe", c.loupe.lead],
    //       ["Tester", c.tester.lead],
    //       ["Colophon", c.colophon.lead],
    //     ].flatMap(([title, lead]) => [`## ${title}`, lead]),
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The Romacode font: the six letters of the wordmark, cut on a 24 × 42 cell from the official SVG
 * logo. `ink` is the letter, `shadow` the lighter shade in its counter. The same outlines live in
 * public/font/glyphs.mjs, which the font download and the GIF worker load at runtime.
 */
/**
 * Each glyph on its 4 × 7 grid of 6-unit modules, top row first: "#" ink, "+" shade, "." empty.
 * Row 0 is the ascender, rows 1–5 the x-height, row 6 the descender.
 */
/** How many modules of each tone a glyph uses. */


/** The corners of a glyph's ink outline, in cell units. The outlines only use M, H, V and Z. */


/**
 * English words spelled with only c, d, e, n, o and p, picked from a dictionary filtered to those
 * letters. Longest first.
 */
/* Analysis. Everything below is derived from the outlines and the module maps above. */

/** One module is 6 cell units, and one cell unit is 20 font units: a module is 120 of 1,000. */
/** The ink outline's contours: one list of corner points per closed path. */


/** Ink and shade cells, each as [column, row]. */


/**
 * The order the construction places a glyph's ink modules: a flood from the lowest-left module,
 * so the letter grows along its strokes the way a pen would draw it.
 */"#;
