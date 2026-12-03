//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/spinner-renderable.ts`.
//!
//! The low-level per-cell spinner painter (`SpinnerRenderable`): pre-segmented
//! glyph rows per frame, an index advanced by animation ticks, and a static or
//! generated color. Not live: it advances only while drawn, so
//! `renderer.idle()` (which mini and the CLI await) still resolves.
//!
// Original imports (mapped to crate modules):
//   import { parseColor, Renderable, RGBA, type ColorInput, type OptimizedBuffer, type RenderableOptions, type RenderContext } from "@romatui/core"
//   import { extend } from "@romatui/solid"
//   import { stringWidth } from "../util/string-width"
//   import { SPINNER_FRAMES } from "./spinner-frames"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::collections::BTreeMap;

use crate::app::Buffer;
use crate::component::spinner_frames::SPINNER_FRAMES;
use crate::theme::color::Rgba;

/// `ColorGenerator` - per (frame, char) color callback.
pub type ColorGenerator = fn(frame_index: usize, char_index: usize, total_frames: usize, total_chars: usize) -> Rgba;

/// `color: RGBA | ColorGenerator`.
#[derive(Debug, Clone, Copy)]
pub enum ColorInput {
    Solid(Rgba),
    Generated(ColorGenerator),
}

/// One segmented glyph: the cluster plus its cell width. The original splits
/// frames with `Intl.Segmenter` and measures via `stringWidth`; here clusters
/// are `char`s and the width table matches `util/string-width`.
#[derive(Debug, Clone)]
pub struct Glyph {
    pub ch: char,
    pub width: usize,
}

/// `SpinnerRenderable` state.
pub struct SpinnerRenderable {
    pub frame_texts: Vec<String>,
    pub glyphs: Vec<Vec<Glyph>>,
    pub frame_width: usize,
    pub interval: u64,
    pub autoplay: bool,
    pub color: ColorInput,
    pub backgroundColor: Rgba,
    pub index: usize,
}

impl Default for SpinnerRenderable {
    fn default() -> SpinnerRenderable {
        SpinnerRenderable {
            frame_texts: SPINNER_FRAMES.iter().map(|frame| (*frame).to_string()).collect(),
            glyphs: SPINNER_FRAMES.iter().map(|frame| segment(frame)).collect(),
            frame_width: 1,
            interval: 80,
            autoplay: true,
            color: ColorInput::Solid(Rgba::default_foreground()),
            backgroundColor: Rgba::transparent(),
            index: 0,
        }
    }
}

impl SpinnerRenderable {
    /// `new(ctx, options)` with the documented defaults
    /// (interval 80, autoplay, default foreground color).
    pub fn new(
        frames: Option<Vec<String>>,
        interval: Option<u64>,
        autoplay: Option<bool>,
        color: Option<ColorInput>,
        backgroundColor: Option<Rgba>,
    ) -> SpinnerRenderable {
        let mut spinner = SpinnerRenderable::default();
        if let Some(frames) = frames {
            spinner.set_frames(frames);
        }
        if let Some(interval) = interval {
            spinner.set_interval(interval);
        }
        if let Some(autoplay) = autoplay {
            spinner.autoplay = autoplay;
        }
        if let Some(color) = color {
            spinner.color = color;
        }
        if let Some(backgroundColor) = backgroundColor {
            spinner.backgroundColor = backgroundColor;
        }
        spinner
    }

    /// `set frames(value)` - re-segments and restarts when the frames change.
    pub fn set_frames(&mut self, value: Vec<String>) {
        if value.len() == self.frame_texts.len() && value.iter().zip(&self.frame_texts).all(|(a, b)| a == b) {
            return;
        }
        self.glyphs = value.iter().map(|frame| segment(frame)).collect();
        self.frame_texts = value;
        self.index = 0;
        self.frame_width = self.glyphs.iter().map(|glyphs| glyphs.iter().map(|glyph| glyph.width).sum()).max().unwrap_or(0);
        self.restart();
    }

    /// `set interval(value)`.
    pub fn set_interval(&mut self, value: u64) {
        if value == self.interval {
            return;
        }
        self.interval = value;
        self.restart();
    }

    /// `set autoplay(value)`.
    pub fn set_autoplay(&mut self, value: bool) {
        if value == self.autoplay {
            return;
        }
        self.autoplay = value;
        self.restart();
    }

    /// `restart()` - the animation fps becomes `1000 / interval` for
    /// autoplaying multi-frame spinners; the shared clock drives it.
    fn restart(&self) {
        let fps = if self.autoplay && self.glyphs.len() > 1 { Some(1000.0 / self.interval as f32) } else { None };
        let _ = fps;
    }

    /// `onAnimationTick(_, ticks)` - advances the frame index.
    pub fn onAnimationTick(&mut self, ticks: usize) {
        if self.glyphs.is_empty() {
            return;
        }
        self.index = (self.index + ticks) % self.glyphs.len();
    }

    /// `renderSelf(buffer)` - draws the active frame glyph by glyph.
    pub fn renderSelf(&self, buf: &mut Buffer, x: usize, y: usize) {
        let Some(glyphs) = self.glyphs.get(self.index) else { return };
        let total = glyphs.len();
        let mut cursor = x;
        for (char_index, glyph) in glyphs.iter().enumerate() {
            let color = match self.color {
                ColorInput::Solid(color) => color,
                ColorInput::Generated(generate) => generate(self.index, char_index, self.glyphs.len(), total),
            };
            buf.put(cursor, y, glyph.ch, color, self.backgroundColor, false);
            cursor += glyph.width;
        }
    }
}

/// Segments a frame into glyphs with their cell widths (basic wide-char
/// table; the full implementation lives in `util/string-width`).
pub fn segment(frame: &str) -> Vec<Glyph> {
    frame.chars().map(|ch| Glyph { ch, width: char_width(ch) }).collect()
}

pub fn char_width(ch: char) -> usize {
    let code = ch as u32;
    if code == 0 {
        return 0;
    }
    // Braille and most combining marks are single width; CJK ranges are wide.
    if (0x1100..=0x115F).contains(&code)
        || (0x2E80..=0xA4CF).contains(&code)
        || (0xAC00..=0xD7A3).contains(&code)
        || (0xF900..=0xFAFF).contains(&code)
        || (0xFE30..=0xFE6F).contains(&code)
        || (0xFF00..=0xFF60).contains(&code)
        || (0xFFE0..=0xFFE6).contains(&code)
        || (0x1F300..=0x1F64F).contains(&code)
        || (0x1F900..=0x1F9FF).contains(&code)
    {
        return 2;
    }
    1
}

/// Shared color-ramp table keyed by char index (the `frame_color` helper the
/// one-cell spinner and title shimmer reuse).
pub fn frame_colors(color: Rgba, total: usize) -> BTreeMap<usize, Rgba> {
    (0..total)
        .map(|index| (index, color.fade(1.0 - 0.15 * (index % 4) as f32)))
        .collect()
}
