//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/arcade/index.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * The arcade 404's reusable parts, for every version of the page (the image-based Arcade404 and
 * the three.js one):
 * - ArcadeChrome: the site's logo and nav where they sit on every page, the hidden h1, ⌘K search,
 *   tooltips and the sound switch.
 * - Sound: startAudio() on mount, play(name), duckAmbience(), mute state; manifest-driven with
 *   synthesised fallbacks; preferredVariant holds the chosen takes.
 * - Screen: drawScreen() draws the CRT (404, glitch, boot, start, select) into any 2D canvas;
 *   ArcadeScreen is the DOM version with real buttons; bootDuration, glitchDuration and bootFrame time them.
 * - GameFrame: a live anoma.ly/arcade game (dev proxy, WebGPU check, click to focus).
 * - ArcadePanel: the touch control panel that drives the game frame.
 * - games: the games, their covers and controls; gameUrl, sendKey and sendMouse.
 */"#;
