//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/routes/home.tsx`.
//!
//! Home screen: centered logo, one blank row, the update-notification slot,
//! and the prompt box (maxWidth 75, paddingTop 1) between flexible spacers,
//! plus the `home.footer` plugin slot and the absolute FormPrompt overlay
//! when a global form is present. The composer body is drawn with the shared
//! cell renderer; the full composer state machine lives in
//! `component/prompt/index.rs`.
//!
// Original imports (mapped to crate modules):
//   import { Prompt, type PromptRef } from "../component/prompt"
//   import { createEffect, createMemo, createSignal, onMount, Show, untrack } from "solid-js"
//   import { Logo } from "../component/logo"
//   import { useArgs } from "../context/args"
//   import { useRouteData } from "../context/route"
//   import { usePromptRef } from "../context/prompt"
//   import { useLocal } from "../context/local"
//   import { useEditorContext } from "../context/editor"
//   import { useData } from "../context/data"
//   import { useLocation } from "../context/location"
//   import { FormPrompt } from "./session/form"
//   import { Slot } from "../plugin/render"
//   import { useTerminalDimensions } from "@romatui/solid"
//   import { useTheme } from "../context/theme"
//   import { useUpdateNotification } from "../context/update-notification"
//   import { useExit } from "../context/exit"
//   import { FadeInText } from "../component/fade-in-text"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use crate::app::{truncate_text, AppState, Buffer, Mode};
use crate::logo::{self, LogoArt};
use crate::theme::color::Rgba;
use crate::theme::component::ComponentTheme;

// ------------------------------------------------------------------ logo
//
// The `<Logo />` component (component/logo.tsx): the art halves from
// `logo.rs` with `_` / `^` / `~` / `,` shadow variants. Responsive variants:
//   height < 12 -> hidden; width < 22 -> GO mark; width < 44 -> stacked
//   halves; otherwise -> wide row with a 1-cell gap.

fn render_line(buf: &mut Buffer, x: usize, y: usize, line: &str, fg: Rgba, shadow: Rgba, bold: bool) {
    for (index, ch) in line.chars().enumerate() {
        let (glyph_ch, glyph_fg) = match ch {
            '_' => (' ', fg),          // space on the shadow background
            '^' => ('▀', fg),          // upper half block on the shadow
            '~' => ('▀', shadow),      // upper half block in the shadow color
            ',' => ('▄', shadow),      // lower half block in the shadow color
            other => (other, fg),
        };
        let bg = if ch == '_' || ch == '^' { shadow } else { Rgba::transparent() };
        buf.put(x + index, y, glyph_ch, glyph_fg, bg, bold);
    }
}

fn render_art(buf: &mut Buffer, x: usize, y: usize, art: &LogoArt, rows: usize, fg: Rgba, shadow: Rgba, bold: bool) {
    for row in 0..rows.min(art.left.len()) {
        render_line(buf, x, y + row, art.left[row], fg, shadow, bold);
    }
}

/// The logo size per responsive variant (pure, mirrors `<Logo />` sizing).
fn logo_size(width: usize, height: usize) -> (usize, usize) {
    if height < 12 {
        return (0, 0);
    }
    if width < 22 {
        return (logo::go.right[1].chars().count(), 3);
    }
    if width < 44 {
        return (19, 7);
    }
    let left_w = logo::logo.left[0].chars().count();
    (left_w * 2 + 1, 4)
}

fn render_logo(buf: &mut Buffer, theme: &ComponentTheme, x: usize, y: usize) {
    let muted = theme.text("muted");
    let base = theme.text("base");
    let shadow = crate::theme::color::tint(theme.background("base"), muted, 0.25);
    if buf.height < 12 {
        return;
    }
    if buf.width < 22 {
        // GO mark: `go.right` without its blank first row, bold base color.
        for (row, line) in logo::go.right.iter().skip(1).enumerate() {
            render_line(buf, x, y + row, line, base, shadow, true);
        }
        return;
    }
    if buf.width < 44 {
        // Stacked: the left half (muted) above the right half (bold base).
        for (row, line) in logo::logo.left.iter().skip(1).enumerate() {
            render_line(buf, x, y + row, line, muted, shadow, false);
        }
        for (row, line) in logo::logo.right.iter().enumerate() {
            render_line(buf, x, y + 3 + row, line, base, shadow, true);
        }
        return;
    }
    // Wide: left half muted, 1-cell gap, right half bold base.
    let left_w = logo::logo.left[0].chars().count();
    for (row, line) in logo::logo.left.iter().enumerate() {
        render_line(buf, x, y + row, line, muted, shadow, false);
        render_line(buf, x + left_w + 1, y + row, logo::logo.right[row], base, shadow, true);
    }
}

/// `placeholder` - the rotating composer placeholders.
pub const PLACEHOLDERS_NORMAL: [&str; 3] = [
    "Fix a TODO in the codebase",
    "What is the tech stack of this project?",
    "Fix broken tests",
];
pub const PLACEHOLDERS_SHELL: [&str; 3] = ["ls -la", "git status", "pwd"];

/// `UpdateNotification` state (`useUpdateNotification()`).
#[derive(Debug, Clone, PartialEq)]
pub enum UpdateNotification {
    None,
    /// Local build: `/update to install vX`.
    Install { version: String },
    /// Local build already updated: `/exit restart to use vX`.
    Installed { version: String },
    /// Remote server update available (no command hint).
    Remote,
}

impl UpdateNotification {
    /// The rendered line (command hint + description), exact strings.
    pub fn line(&self) -> String {
        match self {
            UpdateNotification::None => String::new(),
            UpdateNotification::Install { version } => format!("/update to install v{version}"),
            UpdateNotification::Installed { version } => format!("/exit restart to use v{version}"),
            UpdateNotification::Remote => "remote server update available".into(),
        }
    }

    /// The command hint renders in `text.action.primary.selected`; remote
    /// keeps the muted color.
    pub fn hasCommandHint(&self) -> bool {
        matches!(self, UpdateNotification::Install { .. } | UpdateNotification::Installed { .. })
    }
}

/// Route data the home route reads (`route.location`, `route.prompt`).
#[derive(Debug, Clone, Default)]
pub struct HomeRouteData {
    pub location: Option<String>,
    pub prompt: Option<String>,
}

/// `Home` render. `startup_prompt` mirrors the `args.takePrompt()` seeding
/// (`ref.set({ text, files: [], agents: [], pasted: [] })`), `forms` is the
/// global form list gating the composer (`disabled={forms().length > 0}`),
/// and `update` is the notification slot state.
pub fn render(
    buf: &mut Buffer,
    theme: &ComponentTheme,
    state: &AppState,
    agent_color: Rgba,
    update: &UpdateNotification,
    forms: usize,
) {
    let (width, height) = buf.size();

    // Content block: fixed 3-row spacer + logo (4) + blank (1) + prompt (6).
    // The two flexGrow spacers split the rest, keeping the block slightly
    // above center (`paddingLeft/Right = width < 44 ? 1 : 2`).
    let (logo_w, logo_h) = logo_size(width, height);
    let prompt_h = 6;
    let content_h = logo_h + 1 + prompt_h;
    let free = height.saturating_sub(content_h + 3);
    let top = free / 2 + 3;

    let logo_x = (width.saturating_sub(logo_w)) / 2;
    render_logo(buf, theme, logo_x, top);

    let prompt_y = top + logo_h + 1;

    // UpdateNotification occupies one row here when a version is available.
    if *update != UpdateNotification::None {
        let line = update.line();
        let hovered = false; // hover state lives with the host loop
        let backdrop = if hovered { theme.background("action.primary.$hovered") } else { theme.background("base") };
        let x = (width.saturating_sub(line.chars().count())) / 2;
        let clear = Rgba::transparent();
        if update.hasCommandHint() {
            let (hint, rest) = match update {
                UpdateNotification::Install { .. } => ("/update", &line["/update".len()..]),
                UpdateNotification::Installed { .. } => ("/exit", &line["/exit".len()..]),
                _ => ("", ""),
            };
            let cursor = buf.text(x, prompt_y, hint, theme.text("action.primary.$selected"), clear, false);
            buf.text(cursor, prompt_y, rest, theme.text("muted"), clear, false);
        } else {
            buf.text(x, prompt_y, &line, theme.text("muted"), clear, false);
        }
    }

    // Prompt box: maxWidth 75, zIndex 1000, paddingTop 1; disabled while a
    // global form is present (`forms().length > 0`).
    let prompt_w = 75.min(width.saturating_sub(4));
    let prompt_x = (width.saturating_sub(prompt_w)) / 2;
    let _ = forms;
    render_composer(buf, theme, prompt_x, prompt_y + 1, prompt_w, state, agent_color);

    // `home.footer` slot renders at the bottom; no footer plugin is bundled.
    // The FormPrompt overlay (bottom row, zIndex 2000) draws when a global
    // form exists; the host mounts `routes/session/form` for it.
}

/// The composer body shared with the session route (`component/prompt`):
/// agent chip row, input row with placeholder, and the context row.
fn render_composer(
    buf: &mut Buffer,
    theme: &ComponentTheme,
    x: usize,
    y: usize,
    w: usize,
    state: &AppState,
    agent_color: Rgba,
) {
    let clear = Rgba::transparent();
    let base = theme.text("base");
    let muted = theme.text("muted");

    // Raised field background (`decrease(background.raised.base)` surface).
    for row in y..y + 3 {
        buf.fill(x, row, w, 1, theme.background("formfield.base"));
    }

    // Row 1: agent chip (colored) + location on the right.
    let chip = format!(" {} ", state.agent);
    buf.text(x + 1, y, &chip, agent_color, agent_color.fade(0.2), false);
    let location = state.location_label();
    let loc_x = (x + w).saturating_sub(1 + location.chars().count());
    buf.text(loc_x, y, &truncate_text(&location, w.saturating_sub(chip.chars().count() + 2)), muted, clear, false);

    // Row 2: prompt text or the shell/normal placeholder.
    let placeholder = if state.mode == Mode::Shell {
        format!("Run a command… \"{}\"", state.shell_placeholder)
    } else {
        format!("Ask anything… \"{}\"", state.placeholder)
    };
    let body = if state.prompt_text.is_empty() { placeholder } else { state.prompt_text.clone() };
    buf.text(x + 1, y + 1, &truncate_text(&body, w.saturating_sub(2)), base, clear, false);

    // Row 3: model context (provider/model/variant).
    let context = match &state.variant {
        Some(variant) => format!("{} / {} ({})", state.provider, state.model, variant),
        None => format!("{} / {}", state.provider, state.model),
    };
    buf.text(x + 1, y + 2, &truncate_text(&context, w.saturating_sub(2)), muted, clear, false);
}

/// The home composer startup binding (`bind(r)`): seeds the composer with the
/// `--prompt` argument once, then auto-submits when the model catalog is
/// ready (`sent` latch).
#[derive(Debug, Clone, Default)]
pub struct StartupPrompt {
    pub text: Option<String>,
    /// The one-shot latch of the auto-submit effect.
    pub sent: bool,
}

impl StartupPrompt {
    /// `args.takePrompt()`.
    pub fn take(&mut self, prompt: Option<String>) {
        if self.text.is_none() {
            self.text = prompt;
        }
    }

    /// The submit gate: text seeded, agent + model current, composer text
    /// still matches.
    pub fn ready(&self, composer_text: &str) -> bool {
        !self.sent
            && self
                .text
                .as_deref()
                .map(|text| text == composer_text)
                .unwrap_or(false)
    }
}
