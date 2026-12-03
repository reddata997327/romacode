//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/theme/color.ts`.
//!
//! Color math (`ansiToRgba`, `tint`), ported 1:1. The `RGBA` value type from
//! `@opentui/core` is mirrored by the std-only `Rgba` struct.
//!
// Original imports (mapped to crate modules):
//   import { RGBA } from "@opentui/core"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// The `RGBA` value type (`@opentui/core`): channels normalized to 0..1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Rgba {
    /// `RGBA.fromInts` (0..255 channels, alpha 1).
    pub fn from_ints(r: i64, g: i64, b: i64) -> Rgba {
        Rgba::from_values(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
    }

    pub fn from_values(r: f32, g: f32, b: f32, a: f32) -> Rgba {
        Rgba { r: clamp01(r), g: clamp01(g), b: clamp01(b), a: clamp01(a) }
    }

    /// `RGBA.fromHex` - `#rrggbb`; malformed input resolves to black.
    pub fn from_hex(hex: &str) -> Rgba {
        let hex = hex.trim().trim_start_matches('#');
        if hex.len() != 6 {
            return Rgba::from_ints(0, 0, 0);
        }
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
        Rgba::from_ints(r as i64, g as i64, b as i64)
    }

    /// `RGBA.fromInts(r, g, b, 0)` equivalent.
    pub fn transparent() -> Rgba {
        Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.0 }
    }

    /// `RGBA.defaultForeground()` equivalent used by spinner color defaults.
    pub fn default_foreground() -> Rgba {
        Rgba::from_ints(255, 255, 255)
    }

    /// Scales alpha (used by `fade` and spinner color ramps).
    pub fn fade(self, alpha: f32) -> Rgba {
        Rgba { a: self.a * clamp01(alpha), ..self }
    }

    pub fn to_rgb8(self) -> (u8, u8, u8) {
        (
            (clamp01(self.r) * 255.0).round() as u8,
            (clamp01(self.g) * 255.0).round() as u8,
            (clamp01(self.b) * 255.0).round() as u8,
        )
    }
}

fn clamp01(v: f32) -> f32 {
    v.max(0.0).min(1.0)
}

/// `ansiToRgba(code)` - the 16 base colors, the 6x6x6 cube and the grayscale ramp.
pub fn ansiToRgba(code: i64) -> Rgba {
    if code < 16 {
        const ANSI_COLORS: [&str; 16] = [
            "#000000", "#800000", "#008000", "#808000", "#000080", "#800080", "#008080", "#c0c0c0",
            "#808080", "#ff0000", "#00ff00", "#ffff00", "#0000ff", "#ff00ff", "#00ffff", "#ffffff",
        ];
        return Rgba::from_hex(ANSI_COLORS.get(code.max(0) as usize).copied().unwrap_or("#000000"));
    }

    if code < 232 {
        let index = code - 16;
        let b = index % 6;
        let g = (index / 6) % 6;
        let r = index / 36;
        let val = |x: i64| -> i64 { if x == 0 { 0 } else { x * 40 + 55 } };
        return Rgba::from_ints(val(r), val(g), val(b));
    }

    if code < 256 {
        let gray = (code - 232) * 10 + 8;
        return Rgba::from_ints(gray, gray, gray);
    }

    Rgba::from_ints(0, 0, 0)
}

/// `tint(base, overlay, alpha)` - linear blend toward `overlay`, quantized to
/// 8-bit channels through `RGBA.fromInts` exactly like the original.
pub fn tint(base: Rgba, overlay: Rgba, alpha: f32) -> Rgba {
    let r = base.r + (overlay.r - base.r) * alpha;
    let g = base.g + (overlay.g - base.g) * alpha;
    let b = base.b + (overlay.b - base.b) * alpha;
    Rgba::from_ints(
        (r * 255.0).round() as i64,
        (g * 255.0).round() as i64,
        (b * 255.0).round() as i64,
    )
}

/// snake_case alias for `ansiToRgba` (same function).
pub fn ansi_to_rgba(code: i64) -> Rgba {
    ansiToRgba(code)
}

/// Relative luminance helper (used by `theme/system.rs` for terminal mode).
pub fn luminance(c: Rgba) -> f32 {
    0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b
}
