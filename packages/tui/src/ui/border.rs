//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/ui/border.ts`.
//!
//! Border definitions: `EmptyBorder` and `SplitBorder` with the custom border
//! characters the prompt shell composes from them.
//!
// Original imports (mapped to crate modules):
//   (none - pure data module)

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// The custom border character set (`customBorderChars`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BorderChars {
    pub top_left: &'static str,
    pub bottom_left: &'static str,
    pub vertical: &'static str,
    pub top_right: &'static str,
    pub bottom_right: &'static str,
    pub horizontal: &'static str,
    pub bottom_t: &'static str,
    pub top_t: &'static str,
    pub cross: &'static str,
    pub left_t: &'static str,
    pub right_t: &'static str,
}

pub const EmptyBorder: BorderChars = BorderChars {
    top_left: "",
    bottom_left: "",
    vertical: "",
    top_right: "",
    bottom_right: "",
    horizontal: " ",
    bottom_t: "",
    top_t: "",
    cross: "",
    left_t: "",
    right_t: "",
};

/// `SplitBorder` - borders on the left and right edges only, drawn with the
/// `┃` vertical bar.
pub const SplitBorder: SplitBorderDef = SplitBorderDef {
    border: &["left", "right"],
    customBorderChars: BorderChars { vertical: "┃", ..EmptyBorder },
};

#[derive(Debug, Clone, Copy)]
pub struct SplitBorderDef {
    /// Which edges draw the border.
    pub border: &'static [&'static str],
    pub customBorderChars: BorderChars,
}

/// The prompt's left rail: `SplitBorder` plus the `╹` bottom-left marker.
pub fn prompt_rail_chars() -> BorderChars {
    BorderChars { bottom_left: "╹", ..SplitBorder.customBorderChars }
}

/// The one-row cap under the prompt: `▀` over the prompt background, or a
/// blank row when the background is transparent.
pub fn prompt_cap_chars(transparent: bool) -> BorderChars {
    if transparent {
        BorderChars { horizontal: " ", ..EmptyBorder }
    } else {
        BorderChars { horizontal: "▀", ..EmptyBorder }
    }
}
