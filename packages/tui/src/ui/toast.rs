//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/ui/toast.tsx`.
//!
//! Toast notifications: a queued toast with duration, pause/resume on hover,
//! an optional action, and the raised bordered surface at the top-right of
//! the screen. The timer bookkeeping (startedAt/remaining/paused) is ported
//! so the host loop can drive `tick`.
//!
// Original imports (mapped to crate modules):
//   import { createContext, createSignal, onCleanup, useContext, type ParentProps, Show } from "solid-js"
//   import { createStore } from "solid-js/store"
//   import { useTheme } from "../context/theme"
//   import { useRenderer, useTerminalDimensions } from "@opentui/solid"
//   import { SplitBorder } from "./border"
//   import { TextAttributes } from "@opentui/core"
//   import { errorMessage } from "../util/error"

#![allow(dead_code, unused_variables, unused_imports, non_snake_case, non_upper_case_globals)]

use crate::app::{truncate_text, Buffer};
use crate::theme::color::Rgba;
use crate::theme::component::{ComponentTheme, SurfaceName};

/// `ToastOptions` - a queued toast; `duration` defaults to 5000 ms.
#[derive(Debug, Clone)]
pub struct ToastOptions {
    pub title: Option<String>,
    pub message: String,
    pub variant: ToastVariant,
    pub duration: u64,
    pub action: Option<ToastAction>,
}

/// `ToastAction` - the clickable affordance (`› label`).
#[derive(Debug, Clone)]
pub struct ToastAction {
    pub label: String,
    pub onTrigger: Option<usize>,
}

/// `variant: "info" | "success" | "warning" | "error"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastVariant {
    Info,
    Success,
    Warning,
    Error,
}

impl ToastVariant {
    pub fn as_str(self) -> &'static str {
        match self {
            ToastVariant::Info => "info",
            ToastVariant::Success => "success",
            ToastVariant::Warning => "warning",
            ToastVariant::Error => "error",
        }
    }

    /// The feedback token family backing the border color.
    pub fn feedback(self, theme: &ComponentTheme) -> Rgba {
        theme.feedback(self.as_str())
    }
}

/// `ToastInput` - options without the duration (defaulted by `show`).
impl ToastOptions {
    pub fn new(message: impl Into<String>, variant: ToastVariant) -> ToastOptions {
        ToastOptions { title: None, message: message.into(), variant, duration: 5000, action: None }
    }
}

/// `init()` - the provider value: current toast, queue, and the timer state
/// (the `setTimeout` handle becomes `startedAt`/`remaining` + a paused flag).
pub struct ToastContext {
    pub currentToast: Option<ToastOptions>,
    pub queue: Vec<ToastOptions>,
    started_at: u64,
    remaining: u64,
    paused: bool,
    now_ms: u64,
}

impl Default for ToastContext {
    fn default() -> ToastContext {
        ToastContext {
            currentToast: None,
            queue: Vec::new(),
            started_at: 0,
            remaining: 0,
            paused: false,
            now_ms: 0,
        }
    }
}

impl ToastContext {
    /// The host injects the wall clock (the original reads `Date.now()`).
    pub fn set_clock(&mut self, now_ms: u64) {
        self.now_ms = now_ms;
    }

    /// `show(options)` - replaces the current toast, or queues when paused or
    /// already backed up.
    pub fn show(&mut self, options: ToastOptions) {
        if self.currentToast.is_some() && (self.paused || !self.queue.is_empty()) {
            self.queue.push(options);
            return;
        }
        self.remaining = options.duration;
        self.started_at = self.now_ms;
        self.currentToast = Some(options);
    }

    /// `error(err)` - an error toast with the formatted message.
    pub fn error(&mut self, message: impl Into<String>) {
        self.show(ToastOptions::new(message, ToastVariant::Error));
    }

    /// `pause()` - stops the countdown, remembering the remainder.
    pub fn pause(&mut self) {
        if self.currentToast.is_none() || self.paused {
            return;
        }
        self.paused = true;
        let elapsed = self.now_ms.saturating_sub(self.started_at);
        self.remaining = self.remaining.saturating_sub(elapsed);
    }

    /// `resume()` - restarts the countdown from the remainder.
    pub fn resume(&mut self) {
        if self.currentToast.is_none() || !self.paused {
            return;
        }
        self.paused = false;
        self.started_at = self.now_ms;
    }

    /// `dismiss()` - pops the queue into the current slot.
    pub fn dismiss(&mut self) {
        let next = if self.queue.is_empty() { None } else { Some(self.queue.remove(0)) };
        self.currentToast = next;
        match &self.currentToast {
            Some(toast) => {
                self.remaining = toast.duration;
                self.started_at = self.now_ms;
            }
            None => {
                self.paused = false;
            }
        }
    }

    /// `activate()` - runs the action, then dismisses.
    pub fn activate(&mut self) {
        let action = self.currentToast.as_ref().and_then(|toast| toast.action.clone());
        self.dismiss();
        let _ = action.and_then(|action| action.onTrigger);
    }

    /// `toast.pending` - queued count.
    pub fn pending(&self) -> usize {
        self.queue.len()
    }

    /// Timer expiry check the host loop calls instead of `setTimeout`.
    pub fn expired(&self) -> bool {
        match &self.currentToast {
            Some(_) => !self.paused && self.now_ms.saturating_sub(self.started_at) >= self.remaining,
            None => false,
        }
    }
}

/// `ToastSurface` - the raised bordered surface: `SplitBorder` `┃` rails,
/// bold optional title, word-wrapped message, the `› action` / `x`
/// affordance and the `+N more` pending line.
pub fn render(buf: &mut Buffer, theme: &ComponentTheme, toast: &ToastContext) {
    let Some(current) = &toast.currentToast else { return };
    let surface = theme.surface(SurfaceName::Dialog);
    let base = surface.text("base");
    let muted = surface.text("muted");
    let border = current.variant.feedback(&surface);
    let clear = Rgba::transparent();

    // top={1}, right={2}, maxWidth = min(60, width - 6).
    let max_w = 60.min(buf.width.saturating_sub(6)).max(10);
    let lines = wrap_words(&current.message, max_w.saturating_sub(6));
    let title_rows = if current.title.is_some() { 1 } else { 0 };
    let pending_rows = if toast.pending() > 0 { 1 } else { 0 };
    let affordance = current
        .action
        .as_ref()
        .map(|action| format!("› {}", action.label))
        .unwrap_or_else(|| "x".to_string());
    let body_w = lines.iter().map(|line| line.chars().count()).max().unwrap_or(0).max(title_rows * current.title.as_deref().map(|t| t.chars().count()).unwrap_or(0));
    let w = (body_w.max(affordance.chars().count() + 2) + 6).min(max_w);
    let h = 2 + title_rows + lines.len() + pending_rows;
    let x = buf.width.saturating_sub(w + 2);
    let y = 1;

    // Body background.
    for row in y..(y + h).min(buf.height) {
        for col in x..(x + w).min(buf.width) {
            buf.put(col, row, ' ', base, surface.background("raised.high"), false);
        }
    }
    // Left/right rails (`border={["left","right"]}` + SplitBorder `┃`).
    for row in y..(y + h).min(buf.height) {
        buf.put(x, row, '┃', border, surface.background("raised.high"), false);
        if x + w <= buf.width {
            buf.put(x + w - 1, row, '┃', border, surface.background("raised.high"), false);
        }
    }

    let inner_x = x + 2;
    let mut row = y + 1;
    match &current.title {
        Some(title) => {
            buf.text(inner_x, row, &truncate_text(title, w.saturating_sub(6)), base, clear, true);
            let ax = (x + w).saturating_sub(2 + affordance.chars().count());
            buf.text(ax, row, &affordance, muted, clear, false);
            row += 1;
        }
        None => {
            // Message and affordance share the single row.
            let message_w = w.saturating_sub(4 + affordance.chars().count());
            buf.text(inner_x, row, &truncate_text(&current.message, message_w), base, clear, false);
            let ax = (x + w).saturating_sub(2 + affordance.chars().count());
            buf.text(ax, row, &affordance, muted, clear, false);
            row += 1;
        }
    }
    if current.title.is_some() {
        for line in &lines {
            if row >= y + h - if pending_rows > 0 { 2 } else { 1 } {
                break;
            }
            buf.text(inner_x, row, line, base, clear, false);
            row += 1;
        }
    }
    if pending_rows > 0 {
        buf.text(inner_x, y + h - 2, &format!("+{} more", toast.pending()), muted, clear, false);
    }
}

/// `wrapMode="word"` equivalent for the toast body.
fn wrap_words(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut current = String::new();
        for word in paragraph.split(' ') {
            let candidate = current.chars().count() + if current.is_empty() { 0 } else { 1 } + word.chars().count();
            if candidate > width && !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(word);
        }
        lines.push(current);
    }
    lines
}

/// Public word-wrap used by dialogs sharing the toast text layout.
pub fn wrap_words_public(text: &str, width: usize) -> Vec<String> {
    wrap_words(text, width)
}

/// `ToastProvider` / `useToast` - the context is the owned `ToastContext`
/// struct; the provider has no additional chrome.
pub fn useToast() -> ToastContext {
    ToastContext::default()
}
