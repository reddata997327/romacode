//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/spinner-frames.ts`.
//!
//! `SPINNER_FRAMES` - verbatim.
//!
// Original imports (mapped to crate modules):
//   (none - pure data module)

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// The braille spinner frame glyphs, in order.
pub const SPINNER_FRAMES: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

/// Single-character convenience view (every glyph is one char wide).
pub const SPINNER_FRAME_CHARS: [char; 10] = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
