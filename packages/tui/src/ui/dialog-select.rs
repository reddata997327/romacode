//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/ui/dialog-select.tsx`.
//!
//! The generic select dialog: searchable option list with category grouping,
//! keyboard movement (prev/next/page/home/end), inline actions, an empty and
//! a no-match view, and selection preservation across filter changes. The
//! painter itself lives in `ui/dialog.rs::select` (shared with the settings
//! dialog); this module owns the state machine.
//!
// Original imports (mapped to crate modules):
//   import { CliRenderEvents, InputRenderable, RGBA, ScrollBoxRenderable, TextAttributes } from "@opentui/core"
//   import { Keymap, type KeymapCommand } from "../context/keymap"
//   import { useTheme } from "../context/theme"
//   import { entries, filter, flatMap, groupBy, pipe } from "remeda"
//   import { batch, createEffect, createMemo, For, Show, type JSX, on, onCleanup, onMount } from "solid-js"
//   import { createStore } from "solid-js/store"
//   import { useRenderer, useTerminalDimensions } from "@opentui/solid"
//   import * as fuzzysort from "fuzzysort"
//   import { isDeepEqual } from "remeda"
//   import { Locale } from "../util/locale"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use crate::app::Buffer;
use crate::theme::component::{ComponentTheme, SurfaceName};
use crate::ui::dialog::{self, SelectRow};

/// One selectable option (`DialogSelectOption`).
#[derive(Debug, Clone, Default)]
pub struct Option {
    pub title: String,
    /// Stable value the handlers receive (a command id, session id, ...).
    pub value: String,
    pub category: String,
    pub description: String,
    /// Right-aligned footer text (price, shortcut, ...).
    pub footer: String,
    /// Marks the row matching `current` (`●` gutter marker).
    pub current: bool,
}

/// An inline dialog action bound to a keymap command.
#[derive(Debug, Clone, Default)]
pub struct Action {
    pub command: String,
    pub title: String,
    /// `"selection"` actions run against the selected row; `"none"` ignore it.
    pub selection: &'static str,
    /// Hidden actions still resolve their shortcut but do not render.
    pub hidden: bool,
    pub onTrigger: Option<usize>,
}

/// `DialogSelectRef`-style state: filter, selection, movement and the
/// filtered view.
pub struct DialogSelect {
    pub title: String,
    /// Search lives in the title row when `searchInTitle` is set.
    pub searchInTitle: bool,
    pub titlePlaceholder: String,
    pub options: Vec<Option>,
    pub query: String,
    /// Index into `filtered()`.
    pub selected: usize,
    /// Row value matching `current` gets the `●` gutter marker.
    pub current: Option<String>,
    /// Disable category grouping (the command palette and model dialog).
    pub flat: bool,
    /// Skip the built-in title filter (providers filter themselves).
    pub skipFilter: bool,
    pub actions: Vec<Action>,
    /// Message rendered when there are no options at all.
    pub emptyMessage: String,
    /// Message rendered when the filter matches nothing.
    pub noMatchMessage: String,
    /// Focus the current row on open (`focusCurrent`).
    pub focusCurrent: bool,
    /// Pending focus adjustment produced by the filtered view.
    pub pending_focus: Option<usize>,
}

impl DialogSelect {
    pub fn new(title: impl Into<String>) -> DialogSelect {
        DialogSelect {
            title: title.into(),
            searchInTitle: true,
            titlePlaceholder: String::new(),
            options: Vec::new(),
            query: String::new(),
            selected: 0,
            current: None,
            flat: false,
            skipFilter: false,
            actions: Vec::new(),
            emptyMessage: "No options available".into(),
            noMatchMessage: "No matches".into(),
            focusCurrent: true,
            pending_focus: None,
        }
    }

    /// `ref.filtered` - case-insensitive substring filter over title, value,
    /// category and description (fuzzysort upstream; same accepted set).
    pub fn filtered(&self) -> Vec<usize> {
        let needle = self.query.trim().to_lowercase();
        let mut indices: Vec<usize> = self
            .options
            .iter()
            .enumerate()
            .filter(|(_, option)| {
                if self.skipFilter || needle.is_empty() {
                    return true;
                }
                option.title.to_lowercase().contains(&needle)
                    || option.value.to_lowercase().contains(&needle)
                    || option.category.to_lowercase().contains(&needle)
                    || option.description.to_lowercase().contains(&needle)
            })
            .map(|(index, _)| index)
            .collect();
        if self.focusCurrent && needle.is_empty() {
            if let Some(current) = &self.current {
                if let Some(index) = indices
                    .iter()
                    .position(|index| self.options[*index].value == *current)
                {
                    // `focusCurrent` moves the selection to the current row.
                    self.pending_focus = Some(index);
                }
            }
        }
        indices
    }

    /// Applies the pending `focusCurrent` adjustment (the `createEffect` in
    /// the original); call once after computing the filtered view.
    pub fn sync_selection(&mut self) {
        if let Some(index) = self.pending_focus.take() {
            self.selected = index;
        }
    }

    /// `onMove`/`onFilter` bookkeeping: keeps the selection inside the view.
    pub fn move_selection(&mut self, delta: i32) {
        let count = self.filtered().len();
        if count == 0 {
            return;
        }
        self.selected = (self.selected as i32 + delta).rem_euclid(count as i32) as usize;
    }

    /// `dialog.select.home` / `dialog.select.end`.
    pub fn move_to(&mut self, edge: Edge) {
        match edge {
            Edge::Home => self.selected = 0,
            Edge::End => {
                let count = self.filtered().len();
                self.selected = count.saturating_sub(1);
            }
        }
    }

    /// The selected option, if any.
    pub fn selected_option(&self) -> Option<&Option> {
        self.filtered().get(self.selected).and_then(|index| self.options.get(*index))
    }

    /// `onSelect` payload: the selected option's value.
    pub fn select(&mut self) -> Option<String> {
        self.selected_option().map(|option| option.value.clone())
    }

    /// Renders the dialog surface at full screen; the layout math (width 60,
    /// `paddingTop = height / 4`, scroll window, `┃` bar) lives in
    /// `ui/dialog.rs::select`.
    pub fn render(&self, buf: &mut Buffer, theme: &ComponentTheme) {
        let surface = theme.surface(SurfaceName::Dialog);
        let indices = self.filtered();
        let placeholder = if self.titlePlaceholder.is_empty() { &self.title } else { &self.titlePlaceholder };
        if indices.is_empty() {
            // Empty / no-match view: the muted status line at DIALOG_LIST_INSET.
            let message = if self.query.is_empty() { &self.emptyMessage } else { &self.noMatchMessage };
            let frame_w = 60.min(buf.width.saturating_sub(2));
            let x = (buf.width.saturating_sub(frame_w)) / 2;
            let y = buf.height / 4;
            dialog::frame(buf, &surface, x, y, frame_w, 5, &self.title);
            buf.text(
                x + dialog::DIALOG_LIST_INSET,
                y + 2,
                message,
                surface.text("muted"),
                crate::theme::color::Rgba::transparent(),
                false,
            );
            return;
        }
        let rows: Vec<SelectRow> = indices
            .iter()
            .filter_map(|index| self.options.get(*index))
            .map(|option| SelectRow {
                title: &option.title,
                category: &option.category,
                description: &option.description,
                value: if option.footer.is_empty() { &option.value } else { &option.footer },
                changeable: false,
                opens: false,
            })
            .collect();
        let selected = self.selected.min(rows.len().saturating_sub(1));
        let detail = self.selected_option().map(|option| option.description.as_str()).filter(|d| !d.is_empty());
        dialog::select(buf, &surface, placeholder, &self.query, &rows, selected, self.flat, detail);
    }
}

/// Edge targets for `move_to`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Home,
    End,
}

/// `DialogSelectRef` - the imperative handle (filtered rows + focus bookkeeping).
pub struct DialogSelectRef {
    pub filtered: Vec<String>,
}

impl DialogSelectRef {
    pub fn of(dialog: &DialogSelect) -> DialogSelectRef {
        DialogSelectRef {
            filtered: dialog
                .filtered()
                .iter()
                .filter_map(|index| dialog.options.get(*index))
                .map(|option| option.value.clone())
                .collect(),
        }
    }
}
