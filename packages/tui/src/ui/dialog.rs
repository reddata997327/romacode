//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/ui/dialog.tsx`.
//!
//! Base modal kit: the dialog stack (provider + `useDialog`) plus the shared
//! chrome every dialog composes from - `Dialog` backdrop, `DialogHeader`,
//! `DialogLayout`, `DialogFooter`, `DialogButtons`, `DialogBleed` - and the
//! `DialogSelect` painter shared by the settings and command dialogs (the
//! port of `ui/dialog-select.tsx`'s new-designs layout).
//!
// Original imports (mapped to crate modules):
//   import { useRenderer, useTerminalDimensions } from "@opentui/solid"
//   import { batch, children, createContext, createEffect, createSignal, For, onCleanup, Show, useContext, type JSX, type ParentProps } from "solid-js"
//   import { Keymap } from "../context/keymap"
//   import { ThemeContextProvider, useTheme } from "../context/theme"
//   import { InputRenderable, MouseButton, Renderable, RGBA, TextAttributes } from "@opentui/core"
//   import { createStore } from "solid-js/store"
//   import { useToast } from "./toast"
//   import { useClipboard } from "../context/clipboard"
//   import { useConfig, useNewDesigns } from "../config"
//   import { copy, copyOnSelectRelease } from "../util/selection"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use crate::app::{truncate_text, Buffer};
use crate::theme::color::Rgba;
use crate::theme::component::{ComponentTheme, SurfaceName};

// ------------------------------------------------------------- dialog sizes

pub type DialogSize = &'static str; // "medium" | "large" | "xlarge"

pub const DIALOG_INSET: usize = 3;
/// List rows reserve a 1-cell gutter for the ▌ bar / ● marker.
pub const DIALOG_LIST_INSET: usize = DIALOG_INSET + 1;

/// `dialogWidth(size)` - 116 for xlarge, 88 for large, 60 otherwise.
pub fn dialogWidth(size: &str) -> usize {
    if size == "xlarge" {
        return 116;
    }
    if size == "large" {
        return 88;
    }
    60
}

// ------------------------------------------------------------ dialog stack

/// One entry of the modal stack: the rendered element id plus its close hook.
#[derive(Debug, Clone, Default)]
pub struct StackEntry {
    /// Element factory id (the JSX closure becomes an id into the host tree).
    pub element: Option<String>,
    pub onClose: Option<String>,
    pub key: Option<String>,
}

/// `init()` from `dialog.tsx` - the provider value. `replace` closes every
/// current entry, `clear` closes all and resets size/centering; the keymap
/// "modal" layer and the escape/ctrl+c close commands are bound by the host.
#[derive(Debug, Clone, Default)]
pub struct DialogContext {
    pub stack: Vec<StackEntry>,
    pub size: DialogSize,
    pub centered: bool,
}

impl DialogContext {
    pub fn new() -> DialogContext {
        DialogContext { stack: Vec::new(), size: "medium", centered: false }
    }

    /// `replace(input, onClose?, options?)`.
    pub fn replace(
        &mut self,
        element: impl Into<String>,
        onClose: Option<String>,
        key: Option<String>,
        size: Option<DialogSize>,
    ) {
        self.stack.clear();
        self.size = size.unwrap_or("medium");
        self.centered = false;
        self.stack.push(StackEntry { element: Some(element.into()), onClose, key });
    }

    /// `setSize(size)`.
    pub fn setSize(&mut self, size: DialogSize) {
        self.size = size;
    }

    /// `setCentered(centered)`.
    pub fn setCentered(&mut self, centered: bool) {
        self.centered = centered;
    }

    /// `clear()` - closes every entry and resets the chrome.
    pub fn clear(&mut self) {
        self.stack.clear();
        self.size = "medium";
        self.centered = false;
    }

    /// Escape/ctrl+c path: closes only the top entry, invoking its hook.
    pub fn pop(&mut self) {
        if let Some(entry) = self.stack.pop() {
            let _ = entry.onClose;
        }
    }

    /// `useDialog()` accessor semantics: present unless the provider is missing.
    pub fn current(&self) -> Option<&StackEntry> {
        self.stack.last()
    }
}

// ------------------------------------------------------------ shared chrome

/// Draws the shared dialog chrome: raised background, border, bold title
/// (the `Dialog` + `DialogHeader` composition in the cell renderer).
pub fn frame(buf: &mut Buffer, theme: &ComponentTheme, x: usize, y: usize, w: usize, h: usize, title: &str) {
    buf.fill(x, y, w, h, theme.background("raised.base"));
    let border = theme.border("base");
    for row in y..(y + h).min(buf.height) {
        for col in x..(x + w).min(buf.width) {
            let edge_row = row == y || row == y + h - 1;
            let edge_col = col == x || col == x + w - 1;
            if edge_row || edge_col {
                buf.put(col, row, ' ', Rgba::transparent(), border, false);
            }
        }
    }
    buf.text(x + 2, y + 1, &truncate_text(title, w.saturating_sub(4)), theme.text("base"), Rgba::transparent(), true);
}

/// `DialogHeader` - title row with the right-aligned `esc` close hint; an
/// optional muted description renders under the row (new-designs).
pub fn header(buf: &mut Buffer, theme: &ComponentTheme, x: usize, y: usize, w: usize, title: &str, description: Option<&str>) {
    let inset = DIALOG_INSET;
    let title_w = w.saturating_sub(inset * 2 + 5);
    buf.text(x + inset, y, &truncate_text(title, title_w), theme.text("base"), Rgba::transparent(), false);
    buf.text(x + w - inset - 3, y, "esc", theme.text("muted"), Rgba::transparent(), false);
    if let Some(description) = description {
        buf.text(x + inset, y + 1, &truncate_text(description, w.saturating_sub(inset * 2)), theme.text("muted"), Rgba::transparent(), false);
    }
}

/// `DialogFooterAction` - a clickable footer action; `command` resolves its
/// key label through the keymap when `key` is not set.
#[derive(Debug, Clone, Default)]
pub struct DialogFooterAction {
    pub title: String,
    pub key: Option<String>,
    pub command: Option<String>,
    pub onTrigger: Option<usize>,
    pub disabled: bool,
    /// Overrides title and key color, e.g. for a "copied" confirmation.
    pub color: Option<Rgba>,
}

/// `DialogFooterActions` - `secondary` holds dialog-level actions on the
/// left, `primary` holds actions on the selected item on the right.
#[derive(Debug, Clone, Default)]
pub struct DialogFooterActions {
    pub secondary: Vec<DialogFooterAction>,
    pub primary: Vec<DialogFooterAction>,
}

/// `DialogFooter` - renders the action groups in one row: secondary on the
/// left, primary right-aligned; every item shows `title key`.
pub fn footer(buf: &mut Buffer, theme: &ComponentTheme, x: usize, y: usize, w: usize, actions: &DialogFooterActions) {
    let mut cursor = x + DIALOG_INSET;
    for action in &actions.secondary {
        cursor = footer_item(buf, theme, cursor, y, action, "secondary");
    }
    // Right-align the primary group.
    let mut widths = Vec::new();
    for action in &actions.primary {
        let label_w = action.title.chars().count() + action.key.as_deref().map(|k| k.chars().count() + 1).unwrap_or(0);
        widths.push(label_w);
    }
    let mut right = x + w.saturating_sub(DIALOG_INSET);
    for (action, width) in actions.primary.iter().zip(widths.iter()).rev() {
        right = right.saturating_sub(*width);
        let _ = footer_item(buf, theme, right, y, action, "primary");
    }
}

fn footer_item(buf: &mut Buffer, theme: &ComponentTheme, x: usize, y: usize, action: &DialogFooterAction, variant: &str) -> usize {
    let fg = if action.disabled {
        theme.text(&format!("action.{variant}.$disabled"))
    } else {
        action.color.unwrap_or_else(|| theme.text("base"))
    };
    let mut cursor = buf.text(x, y, &action.title, fg, Rgba::transparent(), false);
    if let Some(key) = &action.key {
        cursor = buf.text(cursor, y, &format!(" {key}"), theme.text("muted"), Rgba::transparent(), false);
    }
    cursor
}

/// `DialogButton` + `DialogButtons` - a right-aligned row of buttons; the
/// active one carries the focused background.
pub fn buttons(buf: &mut Buffer, theme: &ComponentTheme, x: usize, y: usize, w: usize, labels: &[&str], active: usize) {
    let mut right = x + w.saturating_sub(DIALOG_INSET);
    for (index, label) in labels.iter().enumerate().rev() {
        let width = label.chars().count() + 2; // 1-cell padding per side
        right = right.saturating_sub(width);
        let is_active = index == active;
        if is_active {
            buf.fill(right, y, width, 1, theme.background("action.primary.$focused"));
        }
        let fg = if is_active {
            theme.text("action.primary.$focused")
        } else {
            theme.text("muted")
        };
        buf.text(right + 1, y, label, fg, Rgba::transparent(), false);
    }
}

/// `DialogBleed` - a raised band spanning the layout's side padding.
pub fn bleed(buf: &mut Buffer, theme: &ComponentTheme, x: usize, y: usize, w: usize, h: usize) {
    buf.fill(x.saturating_sub(DIALOG_INSET), y, w + DIALOG_INSET * 2, h, theme.background("raised.high"));
}

// ---------------------------------------------------------- DialogSelect
//
// Ported from `ui/dialog-select.tsx` with the shipped "new-designs"
// experiment (on unless turned off): width 60, `paddingTop = height / 4`,
// search in the title row, edge-to-edge rows with a `┃` selection bar,
// right-aligned `‹ value ›` for changeable rows, muted bold category
// headers, and the selected option's detail line under the list.

pub struct SelectRow<'a> {
    pub title: &'a str,
    pub category: &'a str,
    pub description: &'a str,
    pub value: &'a str,
    /// Settings rows are changeable: the active row shows `‹ value ›`.
    pub changeable: bool,
    /// The row opens a picker instead of cycling: `  value ↵`.
    pub opens: bool,
}

/// Draws the DialogSelect used by the Settings and Commands dialogs.
/// `flat` disables category grouping (the command palette uses `flat`).
pub fn select(
    buf: &mut Buffer,
    theme: &ComponentTheme,
    placeholder: &str,
    filter: &str,
    rows: &[SelectRow],
    selected: usize,
    flat: bool,
    detail: Option<&str>,
) {
    let screen_w = buf.width;
    let screen_h = buf.height;
    let w = dialogWidth("medium").min(screen_w.saturating_sub(2));
    let x = (screen_w.saturating_sub(w)) / 2;

    enum Entry {
        Header(usize),
        Blank,
        Option(usize),
    }
    let mut entries: Vec<Entry> = Vec::new();
    let mut selected_entry = 0usize;
    if flat {
        for (index, _) in rows.iter().enumerate() {
            if index == selected {
                selected_entry = entries.len();
            }
            entries.push(Entry::Option(index));
        }
    } else {
        let mut last: Option<&str> = None;
        for (index, row) in rows.iter().enumerate() {
            if last != Some(row.category) {
                if last.is_some() {
                    entries.push(Entry::Blank);
                }
                entries.push(Entry::Header(index));
                last = Some(row.category);
            }
            if index == selected {
                selected_entry = entries.len();
            }
            entries.push(Entry::Option(index));
        }
    }

    let limit = (screen_h / 2).saturating_sub(6).max(1);
    let list_h = entries.len().min(limit);
    let detail_rows = if detail.is_some() { 2 } else { 0 };
    let h = list_h + 4 + detail_rows;
    let y = (screen_h / 4).min(screen_h.saturating_sub(h).max(0));

    let dialog = theme.surface(SurfaceName::Dialog);
    let bg = dialog.background_base();
    let clear = Rgba::transparent();
    let base = dialog.text("base");
    let muted = dialog.text("muted");
    let active = dialog.text("action.primary.$focused");
    let bar = dialog.text("formfield.focused");
    let secondary = dialog.text("action.secondary.$focused");

    // Opaque panel.
    for yy in y..(y + h).min(screen_h) {
        for xx in x..(x + w).min(screen_w) {
            buf.put(xx, yy, ' ', base, bg, false);
        }
    }

    // Header: search input replaces the title; esc sits on the right.
    let shown = if filter.is_empty() { placeholder } else { filter };
    let shown_fg = if filter.is_empty() { muted } else { base };
    buf.text(x + 4, y + 1, &truncate_text(shown, w.saturating_sub(12)), shown_fg, clear, false);
    buf.text(x + w - 7, y + 1, "esc", muted, clear, false);

    let top = y + 3;
    let bottom = top + list_h;
    let offset = if entries.len() > list_h {
        selected_entry.saturating_sub(list_h.saturating_sub(1))
    } else {
        0
    };
    let mut row = top;
    for entry in entries.iter().skip(offset) {
        if row >= bottom {
            break;
        }
        match entry {
            Entry::Blank => {
                row += 1;
            }
            Entry::Header(index) => {
                let category = rows[*index].category;
                buf.text(x + 4, row, &truncate_text(category, w.saturating_sub(8)), muted, clear, true);
                row += 1;
            }
            Entry::Option(index) => {
                let option = &rows[*index];
                let is_selected = *index == selected;
                // Edge-to-edge row: 1-cell bar then the row body.
                buf.put(x, row, if is_selected { '┃' } else { ' ' }, if is_selected { bar } else { clear }, clear, false);
                let title_fg = if is_selected { active } else { base };
                let value = if option.changeable {
                    if is_selected && option.opens {
                        format!("  {} ↵", option.value)
                    } else if is_selected {
                        format!("‹ {} ›", option.value)
                    } else {
                        format!("  {}  ", option.value)
                    }
                } else {
                    option.value.to_string()
                };
                let value_w = value.chars().count();
                let value_x = (x + w).saturating_sub(2 + value_w);
                let title_x = x + 4;
                let title_room = value_x.saturating_sub(title_x + 1);
                buf.text(title_x, row, &truncate_text(option.title, title_room), title_fg, clear, false);
                if !option.description.is_empty() {
                    let used = option.title.chars().count() + 1;
                    let room = value_x.saturating_sub(title_x + used + 1);
                    if room > 2 {
                        buf.text(title_x + used, row, &truncate_text(option.description, room), secondary, clear, false);
                    }
                }
                if !value.is_empty() {
                    let value_fg = if is_selected { active } else { muted };
                    buf.text(value_x, row, &value, value_fg, clear, false);
                }
                row += 1;
            }
        }
    }

    // Selected setting description under the list (`paddingTop={1}`).
    if let Some(detail) = detail {
        if !detail.is_empty() {
            let detail_y = top + list_h + 1;
            buf.text(x + 4, detail_y, &truncate_text(detail, w.saturating_sub(8)), muted, clear, false);
        }
    }
}
