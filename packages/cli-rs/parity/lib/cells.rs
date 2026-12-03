//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/lib/cells.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { OptimizedBuffer } from "@romatui/core"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Fixture {
    pub width: f64,
    pub height: f64,
    pub rows: Vec<String /* (string | string[]) */>,
    pub styles: Vec<String>,
    pub runs: Vec<Vec<String /* [number, number] */>>,
}
// Original TypeScript signature (returns Fixture).
pub fn readCells(_buffer: OptimizedBuffer) {
    // const reader = buffer as unknown as {
    //     withResolvedChars<T>(
    //       options: { addLineBreaks: boolean; cellLengths: boolean },
    //       callback: (bytes: Uint8Array, cells: Planes, lengths: Uint8Array) => T,
    //     ): T
    //   }
    //   return reader.withResolvedChars({ addLineBreaks: false, cellLengths: true }, (bytes, cells, lengths) => {
    //     const decoder = new TextDecoder("utf-8", { ignoreBOM: true })
    //     const styles = new Map<string, number>()
    //     const rows: Fixture["rows"] = []
    //     const runs: Fixture["runs"] = []
    //     let offset = 0
    //     for (let y = 0; y < cells.height; y++) {
    //       const symbols: string[] = []
    //       const row: [number, number][] = []
    //       for (let x = 0; x < cells.width; x++) {
    //         const index = y * cells.width + x
    //         const end = offset + lengths[index]
    //         symbols.push(decoder.decode(bytes.subarray(offset, end)))
    //         offset = end
    //         const key = `${color(cells.fg, index)} ${color(cells.bg, index)} ${cells.attributes[index] & 0xff}`
    //         const style = styles.get(key) ?? styles.set(key, styles.size).get(key)!
    //         const last = row.at(-1)
    //         if (last && last[0] === style) last[1]++
    //         else row.push([style, 1])
    //       }
    //       rows.push(symbols.every((symbol) => [...symbol].length === 1) ? symbols.join("") : symbols)
    //       runs.push(row)
    //     }
    //     return { width: cells.width, height: cells.height, rows, styles: [...styles.keys()], runs }
    //   })
}
// Original TypeScript signature (async in the original).
pub fn writeFixture(_path: String, _fixture: Fixture) {
    // // One row per line, text and runs together, keeps fixture diffs readable.
    //   const text = [
    //     `{"width":${fixture.width},"height":${fixture.height},"styles":${JSON.stringify(fixture.styles)},"lines":[`,
    //     fixture.rows.map((row, y) => JSON.stringify([row, fixture.runs[y]])).join(",\n"),
    //     "]}",
    //     "",
    //   ].join("\n")
    //   await Bun.write(path, text)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The P-COMP cell fixture format, shared with crates/parity/src/fixture.rs. A fixture is JSON with one
// line per row:
//
//   {"width":40,"height":8,"styles":["#eeeeeeff #0a0a0aff 1",…],"lines":[
//   ["╭──…",[[0,12],[3,28]]],
//   [["a","界","","b",…],[[1,40]]],
//   …
//   ]}
//
// `styles` lists each distinct "fg bg attributes" once. Each entry of `lines` is one row: its text, then
// the [style index, cell count] runs covering the row. The text is a string when every cell holds exactly
// one code point, else an array with one symbol per cell (the trailing cells of a wide grapheme are "").
// A color is `#rrggbbaa`, followed by `@<slot>` for a palette color or `@default` for the terminal
// default; the RGBA part is the fallback snapshot native code keeps for those.

type Planes = { width: number; height: number; fg: Uint16Array; bg: Uint16Array; attributes: Uint32Array }

// The native color word layout (romatui.h): RGBA bytes in the low bytes, the palette slot in the high byte
// of word 0, and the intent (0 RGB, 1 indexed, 2 default) in the high byte of word 1.
const META_SHIFT = 8

// Reads the cells of a buffer with the same native calls romatui-rust's Capture uses
// (ot_buffer_lease_write_resolved_chars with per-cell lengths). RomaTui keeps this reader private; its
// public getSpanLines merges cells into spans, which loses wide-grapheme cell boundaries.




function color(plane: Uint16Array, index: number) {
  const words = plane.subarray(index * 4, index * 4 + 4)
  const rgba = Array.from(words, (word) => (word & 0xff).toString(16).padStart(2, "0")).join("")
  const intent = words[1] >> META_SHIFT
  if (intent === 1) return `#${rgba}@${words[0] >> META_SHIFT}`
  if (intent === 2) return `#${rgba}@default`
  return `#${rgba}`
}"#;
