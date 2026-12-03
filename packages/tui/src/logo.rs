//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/logo.ts`.
//!
// Original imports: none (pure data module).

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// The original wordmark halves (`logo.left` / `logo.right`), verbatim from the
/// TypeScript source. Characters map to rendering variants in
/// `component/logo.rs`: `_` = space on shadow bg, `^` = `▀` on shadow bg,
/// `~` = `▀` in shadow color, `,` = `▄` in shadow color.
pub const logo: LogoArt = LogoArt {
    left: [
        "                   ",
        "█▀▀█ █▀▀█ █▀▀█ █▀▀▄",
        "█__█ █__█ █^^^ █__█",
        "▀▀▀▀ █▀▀▀ ▀▀▀▀ ▀~~▀",
    ],
    right: [
        "             ▄     ",
        "█▀▀▀ █▀▀█ █▀▀█ █▀▀█",
        "█___ █__█ █__█ █^^^",
        "▀▀▀▀ ▀▀▀▀ ▀▀▀▀ ▀▀▀▀",
    ],
};

/// The original "GO" mark (`go.left` / `go.right`), used by the narrow logo
/// variant and the upsell art.
pub const go: LogoArt = LogoArt { left: GO_LEFT, right: GO_RIGHT };

pub const GO_LEFT: [&str; 4] = ["    ", "█▀▀▀", "█_^█", "▀▀▀▀"];
pub const GO_RIGHT: [&str; 4] = ["    ", "█▀▀█", "█__█", "▀▀▀▀"];

#[derive(Debug, Clone, Copy)]
pub struct LogoArt {
    pub left: [&'static str; 4],
    pub right: [&'static str; 4],
}

// ---------------------------------------------------------------------------
// Pixel-block wordmark infrastructure (same letter shapes as the art above,
// rendered from 8x8 sub-cell bitmaps with quadrant block characters).
//
// 8x8 sub-cell bitmaps (`#` filled), drawn with quadrant block characters so
// one terminal cell carries a 2x2 pixel block. Every glyph is exactly 8
// sub-columns wide with a 2 sub-column gap (= 1 cell), so letter boundaries
// land on cell boundaries: 8 glyphs -> 39 cells x 4 rows.
//
// Responsive variants live in `component/logo.rs`:
//   height < 12 -> hidden
//   width >= 43 -> wide    ROMACODE   (39 x 4)
//   width >= 22 -> stacked ROMA/CODE  (19 x 9)
//   otherwise   -> text    ROMACODE   (8 x 1)

pub const GLYPH_W: usize = 8;
pub const GLYPH_H: usize = 8;
/// Sub-columns between letters (2 = one terminal cell).
pub const GAP: usize = 2;

/// Letter order of the wordmark: R O M A | C O D E.
pub const WORD: [char; 8] = ['R', 'O', 'M', 'A', 'C', 'O', 'D', 'E'];

pub fn glyph(c: char) -> [&'static str; GLYPH_H] {
    match c {
        'R' => [
            "#######.",
            "##....##",
            "##....##",
            "#######.",
            "##..##..",
            "##...##.",
            "##....##",
            "##....##",
        ],
        'O' => [
            "########",
            "##....##",
            "##....##",
            "##....##",
            "##....##",
            "##....##",
            "##....##",
            "########",
        ],
        'M' => [
            "##....##",
            "###..###",
            "########",
            "##.##.##",
            "##.##.##",
            "##....##",
            "##....##",
            "##....##",
        ],
        'A' => [
            "...##...",
            "..####..",
            ".##..##.",
            "##....##",
            "########",
            "##....##",
            "##....##",
            "##....##",
        ],
        'C' => [
            ".######.",
            "##....##",
            "##......",
            "##......",
            "##......",
            "##......",
            "##....##",
            ".######.",
        ],
        'D' => [
            "######..",
            "##...##.",
            "##....##",
            "##....##",
            "##....##",
            "##....##",
            "##...##.",
            "######..",
        ],
        'E' => [
            "########",
            "##......",
            "##......",
            "#####...",
            "##......",
            "##......",
            "##......",
            "########",
        ],
        _ => [""; GLYPH_H],
    }
}
