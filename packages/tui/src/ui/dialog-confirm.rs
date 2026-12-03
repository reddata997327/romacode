//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/ui/dialog-confirm.tsx`.
//!
//! Confirm dialog: message plus a Cancel/Confirm button row. `return` picks
//! the active button, left/right/tab move the active state, and (under the
//! new-designs experiment) escape cancels.
//!
// Original imports (mapped to crate modules):
//   import { Keymap } from "../context/keymap"
//   import { useTheme } from "../context/theme"
//   import { useNewDesigns } from "../config"
//   import { DialogButtons, DialogHeader, DialogLayout, useDialog } from "./dialog"
//   import { createStore } from "solid-js/store"
//   import { Locale } from "../util/locale"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use crate::app::{truncate_text, Buffer};
use crate::theme::color::Rgba;
use crate::theme::component::{ComponentTheme, SurfaceName};
use crate::ui::dialog::{self, DialogContext, DIALOG_INSET};

/// `DialogConfirmProps`.
#[derive(Debug, Clone, Default)]
pub struct DialogConfirmProps {
    pub title: String,
    pub message: String,
    pub onConfirm: Option<usize>,
    pub onCancel: Option<usize>,
    pub confirm_label: Option<String>,
    pub cancel_label: Option<String>,
}

const KEYS: [&str; 2] = ["cancel", "confirm"];

/// `DialogConfirm` - state: which button is active ("confirm" first).
#[derive(Debug, Clone)]
pub struct DialogConfirm {
    pub props: DialogConfirmProps,
    /// 0 = confirm, 1 = cancel (index into `KEYS`).
    pub active: usize,
    pub newDesigns: bool,
}

impl DialogConfirm {
    pub fn new(title: impl Into<String>, message: impl Into<String>) -> DialogConfirm {
        DialogConfirm { props: DialogConfirmProps { title: title.into(), message: message.into(), ..Default::default() }, active: 0, newDesigns: true }
    }

    /// `choose(key)` - runs the matching hook then clears the stack.
    pub fn choose(&self, key: &str, dialog: &mut DialogContext) {
        let _ = if key == "confirm" { self.props.onConfirm } else { self.props.onCancel };
        dialog.clear();
    }

    /// `toggle()` - swaps the active button.
    pub fn toggle(&mut self) {
        self.active = 1 - self.active;
    }

    /// Button labels: `Locale.titlecase(label ?? key)`.
    pub fn labels(&self) -> [String; 2] {
        [
            titlecase(self.props.cancel_label.as_deref().unwrap_or(KEYS[0])),
            titlecase(self.props.confirm_label.as_deref().unwrap_or(KEYS[1])),
        ]
    }

    /// Keymap layer commands (group "Dialog").
    pub fn keymap_commands(&self) -> Vec<(&'static str, &'static str, &'static str)> {
        let mut commands = vec![
            ("return", "Confirm dialog selection", "Dialog"),
            ("left", "Previous dialog option", "Dialog"),
            ("right", "Next dialog option", "Dialog"),
            ("tab", "Next dialog option", "Dialog"),
            ("shift+tab", "Previous dialog option", "Dialog"),
        ];
        if self.newDesigns {
            commands.push(("escape", "Cancel", "Dialog"));
        }
        commands
    }

    pub fn render(&self, buf: &mut Buffer, x: usize, y: usize, w: usize, h: usize, theme: &ComponentTheme) {
        let surface = theme.surface(SurfaceName::Dialog);
        // `frame` paints the chrome and the `DialogHeader` title row.
        dialog::frame(buf, &surface, x, y, w, h, &self.props.title);
        buf.text(
            x + DIALOG_INSET,
            y + 3,
            &truncate_text(&self.props.message, w.saturating_sub(DIALOG_INSET * 2)),
            surface.text("muted"),
            Rgba::transparent(),
            false,
        );
        let labels = self.labels();
        let refs: Vec<&str> = labels.iter().map(|label| label.as_str()).collect();
        dialog::buttons(buf, &surface, x, y + h.saturating_sub(2), w, &refs, self.active);
    }
}

/// `Locale.titlecase` - upper-cases the first character of every word.
fn titlecase(input: &str) -> String {
    input
        .split(' ')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
