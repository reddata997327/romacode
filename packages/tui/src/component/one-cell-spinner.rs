//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/one-cell-spinner.tsx`.
//!
//! The one-cell work spinner: renders one glyph from a `OneCellMotion`
//! sequence (intro / loop / once phases with per-frame alpha levels), scaled
//! by `speed` and pausable. Frame evaluation mirrors `ui/one-cell-motion.ts`.
//!
// Original imports (mapped to crate modules):
//   import { parseColor, RGBA, type ColorInput } from "@romatui/core"
//   import { onAnimationTick, useRenderer } from "@romatui/solid"
//   import { createEffect, createMemo, createSignal, onCleanup, Show } from "solid-js"
//   import { oneCellFrame, type OneCellMotion } from "../ui/one-cell-motion"
//   import "./spinner-renderable"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use crate::app::Buffer;
use crate::theme::color::Rgba;

/// `OneCellMotion` - the declarative one-cell animation.
#[derive(Debug, Clone, Default)]
pub struct OneCellMotion {
    /// Loop frames (cycled while running).
    pub frames: Vec<char>,
    /// Per-loop-frame alpha levels (same length as `frames` when present).
    pub levels: Option<Vec<f32>>,
    /// Base interval in milliseconds between loop frames.
    pub interval: u64,
    /// Intro frames shown once before the loop.
    pub intro: Option<Vec<char>>,
    /// Frames shown once when the animation completes.
    pub once: Option<Vec<char>>,
    /// Optional pacing: ramp duration applied to the first loop cycle.
    pub pace: Option<Pace>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Pace {
    pub initial: f32,
}

/// The evaluated frame: glyph, alpha level and completion flag.
#[derive(Debug, Clone, Copy)]
pub struct MotionFrame {
    pub glyph: char,
    pub level: f32,
    pub complete: bool,
}

/// `oneCellFrame(animation, elapsed)` - resolves the frame at `elapsed` ms:
/// intro -> loop (with optional pace ramp) -> once -> complete.
pub fn oneCellFrame(animation: &OneCellMotion, elapsed: f64) -> MotionFrame {
    let loop_frames: Vec<char> = if animation.frames.is_empty() { vec!['▪'] } else { animation.frames.clone() };
    let intro_len = animation.intro.as_ref().map(|frames| frames.len() as f64 * animation.interval as f64).unwrap_or(0.0);
    let once_len = animation.once.as_ref().map(|frames| frames.len() as f64 * animation.interval as f64).unwrap_or(0.0);

    if elapsed < intro_len {
        let frames = animation.intro.as_ref().unwrap();
        let index = (elapsed / animation.interval as f64) as usize;
        return MotionFrame { glyph: frames[index.min(frames.len() - 1)], level: 1.0, complete: false };
    }

    let pace_len = if let Some(pace) = &animation.pace {
        loop_frames.len() as f64 * animation.interval as f64 * pace.initial as f64
    } else {
        0.0
    };
    let loop_len = loop_frames.len() as f64 * animation.interval as f64;
    let paced = elapsed - intro_len;
    if paced < pace_len {
        // The pace ramp stretches the first cycle; alpha ramps in with it.
        let progress = (paced / pace_len.max(1.0)) as f32;
        let index = (paced / (animation.interval as f64 * pace_initial(animation))) as usize % loop_frames.len();
        return MotionFrame { glyph: loop_frames[index], level: progress.max(0.2), complete: false };
    }

    let after_pace = paced - pace_len;
    let cycles = (after_pace / loop_len) as usize;
    let index = ((after_pace / animation.interval as f64) as usize) % loop_frames.len();
    let level = animation
        .levels
        .as_ref()
        .and_then(|levels| levels.get(index).copied())
        .unwrap_or(1.0);
    if cycles >= 1 && once_len > 0.0 && after_pace >= loop_len {
        // The "once" tail only plays when the caller finishes the sequence.
        let once_index = ((after_pace - loop_len) / animation.interval as f64) as usize;
        if let Some(frames) = &animation.once {
            if once_index < frames.len() {
                return MotionFrame { glyph: frames[once_index], level, complete: false };
            }
        }
    }
    MotionFrame { glyph: loop_frames[index], level, complete: false }
}

fn pace_initial(animation: &OneCellMotion) -> f64 {
    animation.pace.map(|pace| (pace.initial.max(1.0)) as f64).unwrap_or(1.0)
}

/// `OneCellSpinner` props/state.
pub struct OneCellSpinner {
    pub animation: OneCellMotion,
    /// `parseColor(props.color)`.
    pub base: Rgba,
    /// `props.animations !== false`.
    pub animations: bool,
    /// Playback speed multiplier.
    pub speed: f32,
    pub paused: bool,
    /// Glow applies the frame alpha to the base color.
    pub glow: bool,
    /// Elapsed milliseconds (the `age` prop seeds it).
    pub elapsed: f64,
    /// Static glyph for the no-animation fallback (default `▪`).
    pub still: Option<char>,
}

impl OneCellSpinner {
    pub fn new(animation: OneCellMotion, color: Rgba) -> OneCellSpinner {
        OneCellSpinner {
            animation,
            base: color,
            animations: true,
            speed: 1.0,
            paused: false,
            glow: true,
            elapsed: 0.0,
            still: None,
        }
    }

    fn sequenced(&self) -> bool {
        self.animation.intro.is_some() || self.animation.once.is_some() || self.animation.pace.is_some()
    }

    /// `frame` memo - the evaluated motion frame at the current elapsed time.
    pub fn frame(&self) -> MotionFrame {
        oneCellFrame(&self.animation, self.elapsed)
    }

    /// `step()` - the tick interval: clamped to [1000/60, 40] ms for
    /// sequenced animations, scaled by speed and the pace initial.
    pub fn step(&self) -> Option<f64> {
        if !self.sequenced() || !self.animations || self.paused || self.frame().complete {
            return None;
        }
        let raw = self.animation.interval as f64 / (self.speed.max(0.001)) as f64 / pace_initial(&self.animation);
        Some(raw.clamp(1000.0 / 60.0, 40.0))
    }

    /// `onAnimationTick` - advances elapsed by the real tick delta.
    pub fn onAnimationTick(&mut self, delta_ms: f64) {
        self.elapsed += delta_ms * (self.speed.max(0.001)) as f64;
    }

    /// `color` memo - the base color with the frame's alpha applied.
    pub fn color(&self) -> Rgba {
        let frame = self.frame();
        if !self.glow {
            return self.base;
        }
        if self.sequenced() {
            return self.base.fade(frame.level);
        }
        // Loop animations pick the alpha from the palette by frame index.
        if let Some(levels) = &self.animation.levels {
            if let Some(level) = levels.get(self.loop_index()).copied() {
                return self.base.fade(level);
            }
        }
        self.base
    }

    fn loop_index(&self) -> usize {
        let frames = &self.animation.frames;
        if frames.is_empty() {
            return 0;
        }
        let intro_len = self.animation.intro.as_ref().map(|frames| frames.len() as f64 * self.animation.interval as f64).unwrap_or(0.0);
        let after_intro = (self.elapsed - intro_len).max(0.0);
        ((after_intro / self.animation.interval as f64) as usize) % frames.len()
    }

    /// Renders the 1x1 cell (`box width={1} height={1}`).
    pub fn render(&self, buf: &mut Buffer, x: usize, y: usize) {
        if !self.animations {
            let still = self.still.unwrap_or('▪');
            buf.put(x, y, still, self.base, Rgba::transparent(), false);
            return;
        }
        buf.put(x, y, self.frame().glyph, self.color(), Rgba::transparent(), false);
    }
}
