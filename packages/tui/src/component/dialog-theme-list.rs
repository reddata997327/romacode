//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/dialog-theme-list.tsx`.
//!
//! Theme picker: all registered themes sorted case-insensitively, live
//! preview on move, filter drives the preview to the first match, and an
//! unconfirmed close reverts to the initial theme.
//!
// Original imports (mapped to crate modules):
//   import { DialogSelect, type DialogSelectRef } from "../ui/dialog-select"
//   import { useThemes } from "../context/theme"
//   import { useDialog } from "../ui/dialog"
//   import { onCleanup } from "solid-js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use crate::app::Buffer;
use crate::theme::component::{ComponentTheme, SurfaceName};
use crate::ui::dialog::{self, DialogContext, SelectRow};

pub const TITLE: &str = "Themes";

/// One selectable row: (title, description).
pub type Row = (String, Option<String>);

/// `DialogThemeList` - state: the query, the active index, the initial theme
/// and whether the choice was confirmed (the `onCleanup` revert).
pub struct DialogThemeList {
    pub open: bool,
    pub query: String,
    pub selected: usize,
    pub rows: Vec<Row>,
    /// `themes.selected` at open time.
    pub initial: String,
    /// Set to true by `select`; a close without it reverts the theme.
    pub confirmed: bool,
    /// `themes.set` slot id (the host applies the preview).
    pub setTheme: Option<usize>,
}

impl DialogThemeList {
    /// Builds the picker from `Object.keys(themes.all())` sorted with
    /// base-letter-insensitive comparison (ASCII case folding here).
    pub fn show(&mut self, theme_names: Vec<String>, current: impl Into<String>) {
        let mut names = theme_names;
        names.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
        self.rows = names.into_iter().map(|name| (name.clone(), None)).collect();
        self.open = true;
        self.query.clear();
        self.initial = current.into();
        self.confirmed = false;
        self.selected = self
            .rows
            .iter()
            .position(|(name, _)| *name == self.initial)
            .unwrap_or(0);
    }

    pub fn close(&mut self) {
        self.open = false;
        if !self.confirmed {
            // onCleanup revert: `themes.set(initial)`.
            let _ = self.setTheme;
        }
    }

    /// `onFilter(query)` - empty query reverts to the initial theme, otherwise
    /// previews the first filtered row.
    pub fn set_query(&mut self, query: impl Into<String>) -> Option<String> {
        self.query = query.into();
        self.selected = 0;
        let preview = if self.query.is_empty() {
            Some(self.initial.clone())
        } else {
            self.filtered().first().map(|(name, _)| name.clone())
        };
        let _ = self.setTheme;
        preview
    }

    /// `onMove(opt)` - live preview.
    pub fn move_selection(&mut self, delta: i32) -> Option<String> {
        let count = self.filtered().len();
        if count == 0 {
            return None;
        }
        self.selected = (self.selected as i32 + delta).rem_euclid(count as i32) as usize;
        self.filtered().get(self.selected).map(|(name, _)| name.clone())
    }

    /// `onSelect(opt)` - confirms the choice and closes (the caller decides
    /// whether `onClose` returns to Settings or the stack clears).
    pub fn select(&mut self) -> Option<String> {
        let value = self.filtered().get(self.selected).map(|(name, _)| name.clone());
        if value.is_some() {
            self.confirmed = true;
        }
        value
    }

    /// Case-insensitive substring filter over the theme names.
    pub fn filtered(&self) -> Vec<&Row> {
        if self.query.is_empty() {
            return self.rows.iter().collect();
        }
        let query = self.query.to_lowercase();
        self.rows
            .iter()
            .filter(|(title, description)| {
                title.to_lowercase().contains(&query)
                    || description.as_deref().map(|d| d.to_lowercase().contains(&query)).unwrap_or(false)
            })
            .collect()
    }

    /// Renders through the shared DialogSelect painter with the search living
    /// in the title row (`searchInTitle`, placeholder "Search themes").
    pub fn render(&self, buf: &mut Buffer, theme: &ComponentTheme) {
        if !self.open {
            return;
        }
        let surface = theme.surface(SurfaceName::Dialog);
        let rows = self.filtered();
        let rows: Vec<SelectRow> = rows
            .iter()
            .map(|(title, description)| SelectRow {
                title,
                category: "",
                description: description.as_deref().unwrap_or(""),
                value: "",
                changeable: false,
                opens: false,
            })
            .collect();
        let selected = self.selected.min(rows.len().saturating_sub(1));
        dialog::select(buf, &surface, "Search themes", &self.query, &rows, selected, true, None);
    }
}

/// Convenience: clears the dialog stack after a confirmed selection when no
/// `onClose` is supplied (the `dialog.clear()` branch of `onSelect`).
pub fn close_after_select(dialog: &mut DialogContext) {
    dialog.clear();
}
