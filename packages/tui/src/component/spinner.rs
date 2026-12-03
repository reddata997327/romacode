//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/spinner.tsx`.
//!
//! `<Spinner />` - frames colored along the activity arc. Without animations
//! it degrades to the static `⋯` glyph; with a `shimmer` color the frame is
//! drawn through `ShimmerText`.
//!
// Original imports (mapped to crate modules):
//   import { createSignal, Show } from "solid-js"
//   import { useTheme } from "../context/theme"
//   import { useConfig } from "../config"
//   import { onAnimationTick, type JSX } from "@romatui/solid"
//   import type { RGBA } from "@romatui/core"
//   import "./spinner-renderable"
//   import { SPINNER_FRAMES } from "./spinner-frames"
//   import { ShimmerText } from "./shimmer-text"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use crate::app::Buffer;
use crate::component::spinner_frames::{SPINNER_FRAME_CHARS, SPINNER_FRAMES};
use crate::theme::color::Rgba;
use crate::theme::component::ComponentTheme;

/// `<Spinner />` state: the animation tick counter plus resolved color.
pub struct Spinner {
    /// 0-based frame index; ticks advance it modulo `SPINNER_FRAMES.len()`.
    pub frame: usize,
    /// `props.color ?? theme.text.muted`.
    pub color: Rgba,
    /// `props.shimmer` color, when the shimmer variant is active.
    pub shimmer: Option<Rgba>,
    /// `config.animations ?? true`.
    pub animations: bool,
    /// Optional label rendered after the glyph.
    pub children: Option<String>,
}

impl Spinner {
    pub fn new(color: Rgba) -> Spinner {
        Spinner { frame: 0, color, shimmer: None, animations: true, children: None }
    }

    /// `onAnimationTick(..., (value) => (value + ticks) % SPINNER_FRAMES.length)`
    /// at 1000/80 fps while shimmering.
    pub fn tick(&mut self, ticks: usize) {
        self.frame = (self.frame + ticks) % SPINNER_FRAMES.len();
    }

    /// The current frame glyph.
    pub fn current(&self) -> &'static str {
        SPINNER_FRAMES[self.frame % SPINNER_FRAMES.len()]
    }

    pub fn render(&self, buf: &mut Buffer, x: usize, y: usize, theme: &ComponentTheme) {
        let clear = Rgba::transparent();
        if !self.animations {
            // Static fallback: `⋯` with the optional label.
            buf.text(x, y, "⋯", self.color, clear, false);
            if let Some(children) = &self.children {
                buf.text(x + 2, y, children, self.color, clear, false);
            }
            return;
        }
        if let Some(shimmer) = self.shimmer {
            // ShimmerText path: "{frame} {children}" tinted by the shimmer
            // color (per-char alpha ramp mirroring the shimmer sweep).
            let text = match &self.children {
                Some(children) => format!("{} {children}", self.current()),
                None => self.current().to_string(),
            };
            for (index, ch) in text.chars().enumerate() {
                let alpha = 1.0 - 0.5 * ((index % 6) as f32 / 6.0);
                buf.put(x + index, y, ch, shimmer.fade(alpha), Rgba::transparent(), false);
            }
            return;
        }
        buf.put(x, y, SPINNER_FRAME_CHARS[self.frame % SPINNER_FRAME_CHARS.len()], self.color, clear, false);
        if let Some(children) = &self.children {
            buf.text(x + 2, y, children, self.color, clear, false);
        }
    }
}

pub use crate::component::spinner_frames::SPINNER_FRAMES;
