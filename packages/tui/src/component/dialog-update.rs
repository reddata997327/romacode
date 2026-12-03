//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/dialog-update.tsx`.
//!
//! Update dialog state machine: `checking` -> `available` / `unavailable` /
//! `current` -> `installing` -> `installed` or `failed`, with the Skip +
//! Update/Restart button row, keyboard movement, and the exact copy strings.
//! The dialog is centered (`dialog.setCentered(true)`).
//!
// Original imports (mapped to crate modules):
//   import { createEffect, createMemo, createResource, createSignal, Match, onCleanup, Show, Switch } from "solid-js"
//   import { Keymap } from "../context/keymap"
//   import { useTheme } from "../context/theme"
//   import type { UpdateState } from "../context/update-notification"
//   import { DialogButtons, DialogHeader, DialogLayout, useDialog } from "../ui/dialog"
//   import { errorMessage } from "../util/error"
//   import { Spinner } from "./spinner"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use crate::app::Buffer;
use crate::theme::component::{ComponentTheme, SurfaceName};
use crate::ui::dialog::{self, DialogContext};

/// `UpdateState` from `context/update-notification` plus the dialog-derived
/// `checking` / `unavailable` / `check-failed` states.
#[derive(Debug, Clone)]
pub enum UpdateState {
    Checking,
    Available { version: String },
    Installing { version: String },
    Installed { version: String },
    Current,
    Unavailable { message: String },
    Failed { message: String },
    CheckFailed { message: String },
}

impl UpdateState {
    /// The dialog title per state (exact strings).
    pub fn title(&self) -> &'static str {
        match self {
            UpdateState::Installing { .. } => "Updating Romacode",
            UpdateState::Available { .. } | UpdateState::Failed { .. } => "Update available",
            _ => "Update",
        }
    }

    /// The body copy per state (exact strings).
    pub fn message(&self) -> String {
        match self {
            UpdateState::Checking => String::new(),
            UpdateState::Available { .. } => {
                "An update is available. After installing, you'll be prompted to restart Romacode.".into()
            }
            UpdateState::Installing { version } => format!("Installing Romacode {version}…"),
            UpdateState::Installed { version } => {
                let _ = version;
                "Update successful! Restart closes Romacode, then run romacode to use the new version.".into()
            }
            UpdateState::Current => "Romacode is already up to date.".into(),
            UpdateState::Unavailable { message } => message.clone(),
            UpdateState::Failed { message } | UpdateState::CheckFailed { message } => message.clone(),
        }
    }

    fn is_error(&self) -> bool {
        matches!(self, UpdateState::Failed { .. } | UpdateState::CheckFailed { .. })
    }
}

/// `DialogUpdate` - host slots (`check`/`skip`/`install`/`restart`) plus the
/// active button index.
pub struct DialogUpdate {
    pub state: UpdateState,
    /// Host slot ids for the update-notification callbacks.
    pub check: Option<usize>,
    pub skip: Option<usize>,
    pub install: Option<usize>,
    pub restart: Option<usize>,
    /// Index into `buttons()`, defaulting to the last button.
    pub active: usize,
}

impl DialogUpdate {
    pub fn new(state: UpdateState) -> DialogUpdate {
        let mut dialog = DialogUpdate { state, check: None, skip: None, install: None, restart: None, active: 0 };
        let count = dialog.buttons().len();
        dialog.active = count.saturating_sub(1);
        dialog
    }

    /// `buttons()` - Skip plus the state-specific confirm action; `installing`
    /// renders no buttons.
    pub fn buttons(&self) -> Vec<(Button, &'static str)> {
        if matches!(self.state, UpdateState::Installing { .. }) {
            return Vec::new();
        }
        let mut buttons = vec![(Button::Skip, "Skip")];
        match &self.state {
            UpdateState::Available { .. } => buttons.push((Button::Update, "Update")),
            UpdateState::Installed { .. } => buttons.push((Button::Restart, "Restart")),
            _ => {}
        }
        buttons
    }

    /// `move(step)` - wraps across the button row.
    pub fn move_active(&mut self, step: i32) {
        let count = self.buttons().len();
        if count > 0 {
            self.active = (self.active as i32 + step).rem_euclid(count as i32) as usize;
        }
    }

    /// `return` - confirms the active button (Skip clears the dialog).
    pub fn confirm(&mut self, dialog: &mut DialogContext) {
        let button = self.buttons().get(self.active).map(|(button, _)| *button);
        match button {
            Some(Button::Skip) => {
                let _ = self.skip;
                dialog.clear();
            }
            Some(Button::Update) => {
                let _ = self.install;
            }
            Some(Button::Restart) => {
                let _ = self.restart;
            }
            None => {}
        }
    }

    /// Renders the centered dialog (frame + body + button row).
    pub fn render(&self, buf: &mut Buffer, theme: &ComponentTheme) {
        let surface = theme.surface(SurfaceName::Dialog);
        let w = dialog::dialogWidth("medium").min(buf.width.saturating_sub(2));
        let x = (buf.width.saturating_sub(w)) / 2;
        let y = buf.height / 4;
        let h = 7;
        dialog::frame(buf, &surface, x, y, w, h, self.state.title());

        let base = surface.text("base");
        let muted = surface.text("muted");
        let error = surface.feedback("error");
        match &self.state {
            UpdateState::Checking => {
                // <Spinner shimmer={theme.text.base}>Checking for updates…</Spinner>
                let spinner = crate::component::spinner::Spinner {
                    frame: 0,
                    color: base,
                    shimmer: Some(base),
                    animations: true,
                    children: Some("Checking for updates…".into()),
                };
                spinner.render(buf, x + dialog::DIALOG_INSET, y + 3, &surface);
            }
            UpdateState::Installing { .. } => {
                let spinner = crate::component::spinner::Spinner {
                    frame: 0,
                    color: base,
                    shimmer: Some(base),
                    animations: true,
                    children: Some(self.state.message()),
                };
                spinner.render(buf, x + dialog::DIALOG_INSET, y + 3, &surface);
            }
            state => {
                let fg = if state.is_error() { error } else { muted };
                let message = state.message();
                for (index, line) in crate::ui::toast::wrap_words_public(&message, w.saturating_sub(dialog::DIALOG_INSET * 2))
                    .into_iter()
                    .take(2)
                    .enumerate()
                {
                    buf.text(x + dialog::DIALOG_INSET, y + 3 + index, &line, fg, crate::theme::color::Rgba::transparent(), false);
                }
            }
        }

        let buttons = self.buttons();
        if !buttons.is_empty() {
            let labels: Vec<&str> = buttons.iter().map(|(_, label)| *label).collect();
            let active = self.active.min(labels.len() - 1);
            dialog::buttons(buf, &surface, x, y + h - 2, w, &labels, active);
        }
    }
}

/// Button ids for `confirm`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Skip,
    Update,
    Restart,
}

/// `DialogUpdate` participates in the modal keymap layer (group "Dialog").
pub fn keymap_commands() -> [(&'static str, &'static str, &'static str); 5] {
    [
        ("return", "Confirm update action", "Dialog"),
        ("left", "Previous update action", "Dialog"),
        ("shift+tab", "Previous update action", "Dialog"),
        ("right", "Next update action", "Dialog"),
        ("tab", "Next update action", "Dialog"),
    ]
}
