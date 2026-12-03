//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/ui/dialog-alert.tsx`.
//!
//! Alert dialog: title + muted message, `return` confirms, the footer's
//! primary action is `ok` on `enter`, and confirming clears the dialog stack.
//!
// Original imports (mapped to crate modules):
//   import { Keymap } from "../context/keymap"
//   import { useTheme } from "../context/theme"
//   import { DialogHeader, DialogLayout, useDialog } from "./dialog"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use crate::app::{truncate_text, Buffer};
use crate::theme::color::Rgba;
use crate::theme::component::{ComponentTheme, SurfaceName};
use crate::ui::dialog::{self, DialogContext, DialogFooterAction, DialogFooterActions, DIALOG_INSET};

/// `DialogAlertProps`.
#[derive(Debug, Clone, Default)]
pub struct DialogAlertProps {
    pub title: String,
    pub message: String,
    /// `onConfirm` slot id (the closure lives with the host).
    pub onConfirm: Option<usize>,
}

/// `DialogAlert` - the stateless modal component.
#[derive(Debug, Clone, Default)]
pub struct DialogAlert {
    pub props: DialogAlertProps,
}

impl DialogAlert {
    pub fn new(title: impl Into<String>, message: impl Into<String>) -> DialogAlert {
        DialogAlert { props: DialogAlertProps { title: title.into(), message: message.into(), onConfirm: None } }
    }

    /// `confirm` - run `onConfirm` then `dialog.clear()`.
    pub fn confirm(&self, dialog: &mut DialogContext) {
        let _ = self.props.onConfirm;
        dialog.clear();
    }

    /// Keymap layer: `return` -> "Confirm alert" (group "Dialog").
    pub fn keymap_commands() -> [(&'static str, &'static str, &'static str); 1] {
        [("return", "Confirm alert", "Dialog")]
    }

    pub fn render(&self, buf: &mut Buffer, x: usize, y: usize, w: usize, h: usize, theme: &ComponentTheme) {
        let surface = theme.surface(SurfaceName::Dialog);
        // `frame` paints the chrome and the `DialogHeader` title row; the
        // separate header row is only needed for descriptions.
        dialog::frame(buf, &surface, x, y, w, h, &self.props.title);
        let clear = Rgba::transparent();
        buf.text(
            x + DIALOG_INSET,
            y + 3,
            &truncate_text(&self.props.message, w.saturating_sub(DIALOG_INSET * 2)),
            surface.text("muted"),
            clear,
            false,
        );
        // Footer: primary `ok` on `enter` (right-aligned).
        let actions = DialogFooterActions {
            primary: vec![DialogFooterAction {
                title: "ok".into(),
                key: Some("enter".into()),
                onTrigger: self.props.onConfirm,
                ..DialogFooterAction::default()
            }],
            secondary: Vec::new(),
        };
        dialog::footer(buf, &surface, x, y + h.saturating_sub(2), w, &actions);
    }
}
