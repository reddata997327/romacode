//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/arcade/pixel-font.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct GlyphsItem {
    pub A: String,
    pub B: String,
    pub C: String,
    pub D: String,
    pub E: String,
    pub F: String,
    pub G: String,
    pub H: String,
    pub I: String,
    pub J: String,
    pub K: String,
    pub L: String,
    pub M: String,
    pub N: String,
    pub O: String,
    pub P: String,
    pub Q: String,
    pub R: String,
    pub S: String,
    pub T: String,
    pub U: String,
    pub V: String,
    pub W: String,
    pub X: String,
    pub Y: String,
    pub Z: String,
    pub 0: String,
    pub 1: String,
    pub 2: String,
    pub 3: String,
    pub 4: String,
    pub 5: String,
    pub 6: String,
    pub 7: String,
    pub 8: String,
    pub 9: String,
    pub _: String,
    pub : String,
}

pub fn glyphs() -> Vec<GlyphsItem> {
    vec![
        GlyphsItem { A: "01110 10001 10001 11111 10001 10001 10001", B: "11110 10001 10001 11110 10001 10001 11110", C: "01111 10000 10000 10000 10000 10000 01111", D: "11110 10001 10001 10001 10001 10001 11110", E: "11111 10000 10000 11110 10000 10000 11111", F: "11111 10000 10000 11110 10000 10000 10000", G: "01111 10000 10000 10111 10001 10001 01111", H: "10001 10001 10001 11111 10001 10001 10001", I: "11111 00100 00100 00100 00100 00100 11111", J: "00111 00010 00010 00010 00010 10010 01100", K: "10001 10010 10100 11000 10100 10010 10001", L: "10000 10000 10000 10000 10000 10000 11111", M: "10001 11011 10101 10101 10001 10001 10001", N: "10001 11001 10101 10011 10001 10001 10001", O: "01110 10001 10001 10001 10001 10001 01110", P: "11110 10001 10001 11110 10000 10000 10000", Q: "01110 10001 10001 10001 10101 10010 01101", R: "11110 10001 10001 11110 10100 10010 10001", S: "01111 10000 10000 01110 00001 00001 11110", T: "11111 00100 00100 00100 00100 00100 00100", U: "10001 10001 10001 10001 10001 10001 01110", V: "10001 10001 10001 10001 10001 01010 00100", W: "10001 10001 10001 10101 10101 10101 01010", X: "10001 10001 01010 00100 01010 10001 10001", Y: "10001 10001 01010 00100 00100 00100 00100", Z: "11111 00001 00010 00100 01000 10000 11111", 0: "01110 10011 10101 10101 11001 10001 01110", 1: "00100 01100 00100 00100 00100 00100 01110", 2: "01110 10001 00001 00110 01000 10000 11111", 3: "11110 00001 00001 01110 00001 00001 11110", 4: "00010 00110 01010 10010 11111 00010 00010", 5: "11111 10000 11110 00001 00001 10001 01110", 6: "00110 01000 10000 11110 10001 10001 01110", 7: "11111 00001 00010 00100 01000 01000 01000", 8: "01110 10001 10001 01110 10001 10001 01110", 9: "01110 10001 10001 01111 00001 00010 01100", _: "00000 00000 00000 01110 00000 00000 00000", : "00000 00000 00000 00000 00000 00000 00000" },
    ]
}
pub const pixelWidth_SOURCE: &str = r#"(text: string) => text.length * 6 - 1"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn pixelCells(_text: String) {
    // return [...text.toUpperCase()].flatMap((char, index) =>
    //     (glyphs[char] ?? glyphs[" "])
    //       .split(" ")
    //       .flatMap((row, y) => [...row].flatMap((bit, x) => (bit === "1" ? [[index * 6 + x, y] as const] : []))),
    //   )
}
pub fn drawPixelText(_ctx: CanvasRenderingContext2D, _text: String, _x: f64, _y: f64, _cell: f64) {
    // for (const [cx, cy] of pixelCells(text)) ctx.fillRect(x + cx * cell, y + cy * cell, cell, cell)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The CRT's 5×7 bitmap font, shared by the SVG text (pixel-text.tsx) and the canvas renderer. */

/** Each glyph is 5 cells wide with 1 cell between glyphs, and 7 cells tall. */
/** The lit cells of `text`, as [x, y] in cell units. */


/** Draw `text` into a 2D canvas with its top-left at (x, y), each cell `cell` px square. */"#;
